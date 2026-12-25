//! BASS FLUTE's part: the umbrella (`bf_sim::brain::bflute`) as music, played with nothing but the flute's own noises
//! where it can: the tongue rammed into the mouth hole for a thump, its big keys slammed for a crack, breath for cloth
//! and wind, its low flutter for thunder, key clicks for rain.
//!
//! HOOK AND POP asks and answers over its four beats: the pop is a ram, a slam and a puff of cloth on the song's root;
//! the flute flips over on two clicks, the hook is drawn back on three falling clicks and a breath in, a breathy fifth
//! swells while the J flies, and the catch slams and runs down 5 4 3 2 into the next pop's 1. **Eight panels, eight
//! notes:** every panel that turns red adds the next step of the scale, so the BIG POP, on the octave with a jet
//! whistle, is heard coming.
//!
//! JUST YOU: thunder on a low flutter, rain in key clicks on the chord, a hum and a note wrung together and choked, a
//! wet SPLOSH. UP AND AWAY: a jet whistle up, overblown harmonics over the climb, a clonk of all the keys on every ring
//! post, a step lower each time, with a long low sway between; the flip is a jet whistle down, and in the freeze the band
//! holds its breath for one whistle tone. ONE DROP: a low note dying into air, one PLIP, umbrellas ticking open all
//! round the crowd, the wind a flutter that swells, a ram for every slam; then a huge breath in, nothing at all, and
//! eight pops at once. After it, its first long plain note.
//!
//! What every blow of the bed and the hits play is theirs; everything but the flute gives way ([`Dip`]) in the two
//! silences and, for a moment, before a BIG POP.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_core::harmony::HarmonyError;
use bf_core::py::{py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError, Samples};
use bf_sound::synth;
use bf_sound::traits::{Bed, Played, Sound};
use bf_sound::voice::engine2::play::{Bend, Mute, Play, Swell, Technique, Vibrato};

use super::kit::rnd;

/// The name the part's errors carry.
const H: &str = "BASS FLUTE";
/// The lowest root its low notes stand on (its lowest note is the C under).
const LOW: i32 = 48;
/// The level of its effects, cloth and iron and water, against its own notes.
const FX: f64 = 1.5;

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// A swell over `over` seconds.
fn swell(from: f64, to: f64, over: f64) -> Option<Swell> {
    Some(Swell { from, to, over })
}

/// A bend of `cents`, from `at` over `over` seconds.
fn bend(cents: f64, at: f64, over: f64) -> Option<Bend> {
    Some(Bend { cents, at, over })
}

/// A drop's lip pop: a tiny bubble, its pitch leaping up as it closes.
fn bubble(f: f64, secs: f64) -> Vec<f64> {
    let n = (secs * SRF) as usize;
    let mut ph = 0.0;
    (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            ph += f * (1.0 + 1.6 * u * u) / SRF;
            dmath::sin(TAU * ph) * dmath::sin(PI * u) * (1.0 - 0.6 * u)
        })
        .collect()
}

/// Two iron posts and a flute: a knock with an unmusical ring to it.
fn clonk(f: f64, seed: u64) -> Vec<f64> {
    let n = (0.5 * SRF) as usize;
    let body = synth::thud(0.5, 2.0 * f, f, seed);
    (0..n)
        .map(|i| {
            let t = i as f64 / SRF;
            let ring: f64 = [
                (1.0, 0.09, 1.0),
                (2.32, 0.06, 0.7),
                (4.17, 0.035, 0.5),
                (5.43, 0.02, 0.35),
            ]
            .iter()
            .map(|(k, d, g)| g * dmath::sin(TAU * f * 2.0 * k * t) * dmath::exp(-t / d))
            .sum();
            // (its last 50 ms fade out: the thud under it is not quite over by then)
            let end = ((n - 1 - i) as f64 / (0.05 * SRF)).min(1.0);
            (0.4 * ring + body.get(i).copied().unwrap_or(0.0)) * end
        })
        .collect()
}

/// Rain on the canvas and the canopies: `secs` of hiss with its drops standing out of it.
fn rain(secs: f64, seed: u64, heavy: bool) -> Vec<f64> {
    let n = ((secs * SRF) as usize).max(64);
    let (lo, hi) = if heavy { (700.0, 7000.0) } else { (1800.0, 8000.0) };
    let mut x = synth::bp(&synth::noise(seed, n), lo, hi, 2);
    let every = if heavy { 0.021 } else { 0.06 };
    for i in 0..(secs / every) as usize {
        // a drop: a tick of 3 ms
        let at = ((i as f64 + rnd(i, 7)) * every * SRF) as usize;
        let g = 0.5 + 1.5 * rnd(i, 8);
        let f = 900.0 + 2600.0 * rnd(i, 9);
        for j in 0..(0.006 * SRF) as usize {
            if let Some(v) = x.get_mut(at + j) {
                let t = j as f64 / SRF;
                *v += g * dmath::sin(TAU * f * t) * dmath::exp(-t / 0.0012);
            }
        }
    }
    let edge = (0.12 * SRF) as usize;
    let last = x.len().saturating_sub(1);
    for (i, v) in x.iter_mut().enumerate() {
        *v *= (i.min(last - i) as f64 / edge as f64).min(1.0);
    }
    x
}

/// The band gives way from `a` to `z`, down to `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dip {
    a: f64,
    z: f64,
    to: f64,
    /// How long it takes to go, and to come back, in seconds.
    go: f64,
    back: f64,
}

impl Dip {
    fn gain(&self, t: f64) -> f64 {
        let down = ((t - self.a) / self.go).clamp(0.0, 1.0);
        let up = ((t - self.z) / self.back).clamp(0.0, 1.0);
        1.0 - (1.0 - self.to) * (down - up).max(0.0)
    }
}

/// The silences of the fight, from its events.
fn dips(mine: &[&Event], t_ko: f64) -> Vec<Dip> {
    let mut out = Vec::new();
    let after = |j: usize, kinds: &[&str]| {
        mine[j + 1..]
            .iter()
            .find(|e| kinds.contains(&e.kind.as_str()))
            .map(|e| e.t)
    };
    for (j, e) in mine.iter().enumerate() {
        match e.kind.as_str() {
            // upside down in the air: everything stops
            "bf_freeze" => {
                let z = after(j, &["bf_fall", "bf_up_end"]).unwrap_or(e.t + 0.4);
                out.push(Dip {
                    a: e.t,
                    z: z - 0.02,
                    to: 0.06,
                    go: 0.03,
                    back: 0.04,
                });
            }
            // the furled umbrellas in the floor: the storm holds its breath, and then there is nothing at all
            "bf_hush" => {
                let z = after(j, &["bf_bloom", "bf_low_end"]).unwrap_or(e.t + 0.4);
                out.push(Dip {
                    a: e.t - 0.1,
                    z: z - 0.01,
                    to: 0.0,
                    go: 0.1,
                    back: 0.02,
                });
            }
            // a moment's room before a BIG POP
            "bf_pop" if e.i(8) == 1 => out.push(Dip {
                a: e.t - 0.09,
                z: e.t - 0.005,
                to: 0.25,
                go: 0.05,
                back: 0.01,
            }),
            _ => {}
        }
    }
    out.retain(|d| d.a < t_ko);
    out
}

/// BASS FLUTE's part.
#[derive(Clone, Copy, Debug)]
pub struct BassFluteSound {
    k: usize,
}

/// Where one of its sounds goes.
struct Desk<'a, 'b> {
    ctx: &'a MusicCtx<'b>,
    mix: &'a mut Mix,
    bus: String,
    pp: String,
    pan: f64,
}

impl Desk<'_, '_> {
    /// The note `play` in its voice: every technique its own under Composed; under Classic, which has the plain note
    /// alone, a stand-in made of noise and thumps.
    fn voiced(&self, play: &Play) -> Samples {
        let play = Play {
            dur: round_nd(play.dur.max(0.03), 3),
            vel: round_nd(play.vel.clamp(0.1, 1.0), 1),
            ..*play
        };
        if let Some(i) = self.ctx.engine2_of(&self.pp) {
            let cap = round_nd(i.natural(&play) + 0.005, 2);
            return Ok(self.ctx.note_played(&self.pp, &play, cap)?.to_vec());
        }
        let (m, d) = (play.midi, play.dur);
        let seed = (m * 31.0) as u64 + 5;
        let f = synth::mtof(m);
        Ok(match play.technique {
            Technique::Slap => synth::thud(0.2, 3.0 * f, 1.5 * f, seed),
            Technique::KeyClick => {
                let ring = synth::chime(m + 12.0, 0.12);
                let tick = synth::hat(0.006, false);
                let n = ring.len().max(tick.len());
                (0..n)
                    .map(|i| 0.4 * ring.get(i).unwrap_or(&0.0) + 0.3 * tick.get(i).unwrap_or(&0.0))
                    .collect()
            }
            Technique::JetWhistle => synth::whoosh(d.max(0.1), 400.0, 4200.0, true, seed),
            Technique::AirTone => {
                let x = synth::whoosh(d.max(0.05) + 0.05, 2.0 * f, 9.0 * f, true, seed);
                x.iter().map(|v| 0.6 * v).collect()
            }
            _ => {
                let x = self.ctx.note(&self.pp, m, d, round_nd(d + 0.12, 2), play.vel)?.to_vec();
                let n = x.len().max(1) as f64;
                let flutter = play.technique == Technique::Flutter;
                x.iter()
                    .enumerate()
                    .map(|(i, v)| {
                        let t = i as f64 / SRF;
                        let s = play.swell.map_or(1.0, |s| {
                            s.from + (s.to - s.from) * (t / s.over.max(0.01)).clamp(0.0, 1.0)
                        });
                        let r = if flutter {
                            0.35 + 0.65 * (0.5 + 0.5 * dmath::cos(TAU * 22.0 * t))
                        } else {
                            1.0
                        };
                        v * s * r * (1.0 - (i as f64 / n) * 0.2)
                    })
                    .collect()
            }
        })
    }

    /// `play` at `t`.
    fn say(&mut self, play: Play, t: f64, gain: f64) -> Played {
        self.say_at(play, t, gain, self.pan)
    }

    fn say_at(&mut self, play: Play, t: f64, gain: f64, pan: f64) -> Played {
        let x = self.voiced(&play)?;
        self.mix.place(&self.bus, &Sig::Mono(x), t, gain, pan);
        Ok(())
    }

    /// An effect at `t`.
    fn fx(&mut self, x: Vec<f64>, t: f64, gain: f64) {
        self.fx_at(x, t, gain, self.pan);
    }

    fn fx_at(&mut self, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        self.mix.place("fx", &Sig::Mono(x), t, FX * gain, pan);
    }

    /// The song's scale on the chord at `t`: its eight steps from the root over `low`.
    fn steps(&self, t: f64, low: i32) -> Result<[i32; 8], MusicError> {
        let h = &self.ctx.harmony;
        let ch = h.chord_at(t);
        let r = h.root_above(ch, low).map_err(bad)?;
        let mut s = [r, r + 2, r + 4, r + 5, r + 7, r + 9, r + 11, r + 12];
        let up = h.scale_notes(r, r + 11, Some(ch)).map_err(bad)?;
        if up.len() == 7 {
            s[..7].copy_from_slice(&up);
        }
        Ok(s)
    }

    /// One key shut with no breath: `gain` is how hard.
    fn click(&mut self, m: i32, t: f64, gain: f64, pan: f64) -> Played {
        let play = Play {
            technique: Technique::KeyClick,
            ..Play::plain(f64::from(m), 0.08, 0.8)
        };
        self.say_at(play, t, gain, pan)
    }

    /// All its keys at once: a handful of taps smeared over 15 ms.
    fn slam(&mut self, root: i32, t: f64, gain: f64) -> Played {
        for (j, m) in [0, 12, 7, 19, 4].into_iter().enumerate() {
            self.click(
                root + m,
                t + 0.0032 * j as f64,
                gain * (1.0 - 0.12 * j as f64),
                self.pan,
            )?;
        }
        Ok(())
    }

    /// The tongue rammed into the mouth hole on `m` (what sounds).
    fn ram(&mut self, m: i32, t: f64, gain: f64) -> Played {
        let play = Play {
            technique: Technique::Slap,
            ..Play::plain(f64::from(m), 0.2, 1.0)
        };
        self.say(play, t, gain)
    }

    /// THE HIT: the ram for its body, the slam for its crack, a puff of air for the cloth.
    fn pop(&mut self, t: f64, size: f64) -> Played {
        let root = self.steps(t, LOW)?[0];
        self.ram(root - 12, t, 0.62 * size)?;
        self.slam(root, t, 0.2 * size)?;
        let puff = Play {
            technique: Technique::AirTone,
            ..Play::plain(f64::from(root + 12), 0.07 + 0.05 * size, 1.0)
        };
        self.say(puff, t + 0.004, 0.24 * size)?;
        // the canopy: a big soft slap of cloth
        let seed = seed_at(t);
        self.fx(synth::thud(0.12 + 0.12 * size, 170.0, 48.0, seed), t, 0.2 * size);
        self.fx(synth::whoosh(0.16, 380.0, 2600.0, true, seed), t - 0.02, 0.13 * size);
        Ok(())
    }

    /// Everything but the flute gives way through `dips`.
    fn hush(&mut self, dips: &[Dip]) {
        let names: Vec<String> = self.mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        for name in names.iter().filter(|n| **n != self.bus) {
            let b = self.mix.gives_way(name);
            for d in dips {
                let i0 = (d.a.max(0.0) * SRF) as usize;
                let i1 = (((d.z + d.back) * SRF) as usize).min(b.len());
                for (i, s) in b.iter_mut().enumerate().take(i1).skip(i0) {
                    let g = d.gain(i as f64 / SRF);
                    s[0] *= g;
                    s[1] *= g;
                }
            }
        }
    }
}

impl BassFluteSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> BassFluteSound {
        BassFluteSound { k }
    }

    fn desk<'a, 'b>(&self, ctx: &'a MusicCtx<'b>, mix: &'a mut Mix) -> Desk<'a, 'b> {
        Desk {
            ctx,
            mix,
            bus: self.bus(ctx),
            pp: ctx.cfg[self.k].pp.clone(),
            pan: if self.k == 0 { -0.15 } else { 0.15 },
        }
    }

    /// What it did up to the K.O.
    fn mine<'a>(&self, ctx: &'a MusicCtx) -> Vec<&'a Event> {
        ctx.rec
            .events
            .iter()
            .take_while(|e| e.t <= ctx.show.t_ko + 0.01)
            .filter(|e| e.who() == Some(self.k) && e.kind.starts_with("bf_"))
            .collect()
    }

    /// The rain that stays after the flight, and the storm's.
    fn weather(d: &mut Desk, mine: &[&Event], end: f64) {
        let first = |kinds: &[&str]| mine.iter().find(|e| kinds.contains(&e.kind.as_str())).map(|e| e.t);
        let sky = first(&["bf_sky"]);
        let hush = first(&["bf_hush", "bf_bloom"]).unwrap_or(end);
        if let Some(a) = first(&["bf_crash", "bf_up_end"]) {
            let z = sky.unwrap_or(end).min(end);
            if z - a > 0.3 {
                d.fx_at(rain(z - a, 71, false), a, 0.014, 0.0);
            }
        }
        if let Some(a) = sky {
            let z = hush.min(end);
            if z - a > 0.3 {
                d.fx_at(rain(z - a, 73, true), a, 0.05, 0.0);
            }
        }
    }

    /// The standard attack's sounds.
    fn hook(d: &mut Desk, mine: &[&Event], j: usize, beat: f64) -> Played {
        let e = mine[j];
        let t = e.t;
        let seed = seed_at(t);
        match e.kind.as_str() {
            "bf_open" => {
                let s = d.steps(t, LOW)?;
                d.ram(s[0] - 12, t, 0.3)?;
                d.fx(synth::whoosh(0.18, 400.0, 2400.0, true, seed), t - 0.02, 0.07);
            }
            // the flute turns over: two clicks
            "bf_furl" => {
                let s = d.steps(t, LOW)?;
                d.click(s[4], t, 0.16, d.pan)?;
                d.click(s[7], d.ctx.q16(t + 0.5 * beat).max(t + 0.08), 0.13, d.pan)?;
                d.fx(synth::whoosh(0.2, 2400.0, 500.0, false, seed), t, 0.05);
            }
            // drawn back: three clicks falling, and a breathy fifth that swells until the J is home
            "bf_aim" => {
                let s = d.steps(t, LOW)?;
                for (i, m) in [s[4], s[2], s[1]].into_iter().enumerate() {
                    d.click(m, t + 0.25 * beat * i as f64, 0.15, d.pan)?;
                }
                let gone = mine[j + 1..]
                    .iter()
                    .find(|n| matches!(n.kind.as_str(), "bf_catch" | "bf_zip" | "bf_break" | "bf_slip"))
                    .map_or(t + 1.3 * beat, |n| n.t);
                let a = t + 0.3 * beat;
                let secs = (gone - a).clamp(0.12, 2.0 * beat);
                let fifth = Play {
                    technique: Technique::Breath,
                    swell: swell(0.45, 1.15, secs),
                    ..Play::plain(f64::from(s[4]), secs, 0.8)
                };
                d.say(fifth, a, 0.3)?;
            }
            // the J leaves
            "bf_cast" => d.fx(synth::whoosh(0.22, 700.0, 4200.0, true, seed), t - 0.02, 0.1),
            // caught: the keys slam, and it runs down into the pop
            "bf_catch" => {
                let s = d.steps(t, LOW)?;
                d.slam(s[0], t, 0.17)?;
                d.fx(synth::chime(79.0, 0.25), t, 0.05);
                d.fx(synth::whoosh(0.3, 3000.0, 700.0, false, seed), t + 0.03, 0.08);
                let secs = e.f(12).max(0.12);
                let step = secs / 4.0;
                for (i, n) in [4usize, 3, 2, 1].into_iter().enumerate() {
                    let last = i == 3;
                    let run = Play {
                        slur_from: (i > 0).then(|| f64::from(s[[4usize, 4, 3, 2][i]] + 12)),
                        tie: !last,
                        bend: if last {
                            bend(-100.0, 0.3 * step, 0.7 * step)
                        } else {
                            None
                        },
                        ..Play::plain(f64::from(s[n] + 12), step, 0.9)
                    };
                    d.say(run, t + step * i as f64, 0.26)?;
                }
            }
            // the J bites the ropes and the flute flies after it: a glide up its own tube
            "bf_zip" => {
                let s = d.steps(t, LOW)?;
                d.slam(s[0], t, 0.12)?;
                let secs = e.f(9).clamp(0.12, 1.0);
                d.fx(synth::whoosh(secs + 0.1, 500.0, 3400.0, true, seed), t, 0.1);
                let up = Play {
                    technique: Technique::Harmonic(2),
                    slur_from: Some(f64::from(s[0] + 12)),
                    ..Play::plain(f64::from(s[4] + 12), secs, 0.8)
                };
                d.say(up, t, 0.2)?;
            }
            // it got away: the breath sags
            "bf_slip" | "bf_break" => {
                let s = d.steps(t, LOW)?;
                let sag = Play {
                    technique: Technique::Breath,
                    bend: bend(-300.0, 0.02, 0.2),
                    swell: swell(1.0, 0.2, 0.26),
                    ..Play::plain(f64::from(s[3]), 0.24, 0.6)
                };
                d.say(sag, t, 0.2)?;
            }
            "bf_pop" => {
                let big = e.i(8) == 1;
                let s = d.steps(t, LOW + 12)?;
                if big {
                    // the eighth panel: the octave, a jet whistle and the whole canopy
                    d.pop(t, 1.5)?;
                    let top = Play {
                        accent: 1.0,
                        swell: swell(1.1, 0.45, 0.9 * beat),
                        ..Play::plain(f64::from(s[7]), 0.9 * beat, 1.0)
                    };
                    d.say(top, t, 0.34)?;
                    let jet = Play {
                        technique: Technique::JetWhistle,
                        ..Play::plain(f64::from(s[0] - 12), 0.42, 1.0)
                    };
                    d.say(jet, t + 0.02, 0.2)?;
                    d.fx(synth::crash(0.7), t, 0.05);
                    d.fx(synth::thud(0.5, 90.0, 32.0, seed), t, 0.24);
                    return Ok(());
                }
                d.pop(t, if e.i(9) == 1 { 1.0 } else { 0.7 })?;
                // the panels it loaded, up the scale
                let (from, to) = (e.i(10).clamp(0, 8), e.i(11).clamp(0, 8));
                for (i, n) in (from..to).enumerate() {
                    let at = t + (0.25 + 0.125 * i as f64) * beat;
                    let note = Play {
                        technique: Technique::Harmonic(2),
                        mute: Mute::Clipped,
                        ..Play::plain(f64::from(s[n as usize]), 0.11 * beat, 0.8)
                    };
                    d.say(note, at, 0.2)?;
                }
            }
            // a blow on the cloth: a muffled ram, and its panel's note
            "bf_tok" => {
                let n = e.i(5).clamp(1, 8) as usize;
                let low = d.steps(t, LOW)?;
                d.ram(low[4] - 12, t, 0.26)?;
                let s = d.steps(t, LOW + 12)?;
                let note = Play {
                    technique: Technique::Harmonic(2),
                    mute: Mute::Clipped,
                    ..Play::plain(f64::from(s[n - 1]), 0.12 * beat, 0.7)
                };
                d.say(note, t + 0.03, 0.16)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// JUST YOU's sounds.
    fn cloud(d: &mut Desk, mine: &[&Event], j: usize, beat: f64) -> Played {
        let e = mine[j];
        let t = e.t;
        match e.kind.as_str() {
            // thunder: a low flutter that comes and goes
            "bf_cloud" => {
                let s = d.steps(t, LOW)?;
                let b = e.f(5).max(0.1);
                for (at, g) in [(0.6, 0.55), (2.1, 1.0)] {
                    let thunder = Play {
                        technique: Technique::Flutter,
                        swell: swell(1.2, 0.25, 1.3 * b),
                        ..Play::plain(f64::from(s[0]), 1.3 * b, 0.9)
                    };
                    d.say(thunder, t + at * b, 0.36 * g)?;
                    d.fx(synth::thud(0.7, 60.0, 34.0, seed_at(t + at)), t + at * b, 0.12 * g);
                }
                let last = mine[j + 1..]
                    .iter()
                    .find(|n| matches!(n.kind.as_str(), "bf_splash" | "bf_cloud_end"))
                    .map_or(t + 7.0 * b, |n| n.t);
                let a = t + b;
                if last - a > 0.3 {
                    d.fx_at(rain(last - a, 67, false), a, 0.03, -d.pan);
                }
            }
            // the rain: clicks on the chord
            "bf_rain" => {
                let s = d.steps(t, LOW + 12)?;
                let i = seed_at(t) as usize;
                let wet = e.i(5) != 0;
                for (q, off) in [(0u64, 0.0), (1, 0.27)] {
                    let m = s[[0usize, 2, 4, 7][(4.0 * rnd(i, 3 + q)) as usize % 4]];
                    let g = if wet && q == 0 { 0.2 } else { 0.1 };
                    d.click(m, t + off * beat, g, -d.pan * 2.0)?;
                }
                if wet {
                    d.fx_at(bubble(620.0 + 300.0 * rnd(i, 5), 0.05), t, 0.09, -d.pan);
                }
            }
            // it lends them its umbrella: a jet whistle of a throw
            "bf_lend" => {
                let s = d.steps(t, LOW)?;
                let throw = Play {
                    technique: Technique::JetWhistle,
                    ..Play::plain(f64::from(s[4]), 0.3, 0.8)
                };
                d.say(throw, t, 0.15)?;
                d.fx(synth::whoosh(0.3, 500.0, 2600.0, true, seed_at(t)), t, 0.07);
            }
            "bf_saved" => {
                let s = d.steps(t, LOW)?;
                d.ram(s[4] - 12, t, 0.3)?;
                for (i, n) in [4usize, 7].into_iter().enumerate() {
                    let ta = Play {
                        technique: Technique::Harmonic(2),
                        ..Play::plain(f64::from(s[n] + 12), 0.2 * beat, 0.7)
                    };
                    d.say(ta, t + 0.25 * beat * i as f64, 0.2)?;
                }
            }
            "bf_home" => {
                let s = d.steps(t, LOW)?;
                d.slam(s[0], t, 0.13)?;
            }
            // wrung out: a hum and a note squeezed together, choked
            "bf_wring" => {
                let s = d.steps(t, LOW)?;
                let secs = e.f(5).clamp(0.15, 1.5);
                let wring = Play {
                    technique: Technique::Sung(7),
                    swell: swell(0.4, 1.3, secs),
                    bend: bend(200.0, 0.0, secs),
                    mute: Mute::Choked,
                    ..Play::plain(f64::from(s[4]), secs, 0.9)
                };
                d.say(wring, t, 0.34)?;
            }
            // SPLOSH
            "bf_splash" => {
                let s = d.steps(t, LOW)?;
                let hit = e.i(5) != 0;
                let g = if hit { 1.0 } else { 0.7 };
                let seed = seed_at(t);
                d.ram(s[0] - 12, t, 0.6 * g)?;
                let wet = Play {
                    technique: Technique::AirTone,
                    swell: swell(1.2, 0.1, 0.35),
                    ..Play::plain(f64::from(s[0] + 12), 0.35, 1.0)
                };
                d.say(wet, t, 0.3 * g)?;
                d.fx_at(synth::thud(0.35, 130.0, 42.0, seed), t, 0.26 * g, -d.pan);
                d.fx_at(synth::whoosh(0.4, 5200.0, 700.0, false, seed), t, 0.15 * g, -d.pan);
                for i in 0..5 {
                    let f = 420.0 + 620.0 * rnd(seed as usize + i, 6);
                    d.fx_at(bubble(f, 0.06), t + 0.1 + 0.055 * i as f64, 0.12 * g, -d.pan);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// UP AND AWAY's sounds.
    fn flight(d: &mut Desk, mine: &[&Event], j: usize, beat: f64) -> Played {
        let e = mine[j];
        let t = e.t;
        let seed = seed_at(t);
        let next = |kinds: &[&str]| {
            mine[j + 1..]
                .iter()
                .find(|n| kinds.contains(&n.kind.as_str()))
                .map(|n| n.t)
        };
        match e.kind.as_str() {
            // the wind takes it: a jet whistle, and harmonics climbing over the ring
            "bf_up" => {
                let s = d.steps(t, LOW)?;
                let b = e.f(8).max(0.1);
                d.slam(s[0], t, 0.16)?;
                let jet = Play {
                    technique: Technique::JetWhistle,
                    ..Play::plain(f64::from(s[0]), 0.9 * b, 1.0)
                };
                d.say(jet, t, 0.24)?;
                d.fx(synth::whoosh(2.2 * b, 180.0, 1500.0, true, seed), t, 0.13);
                let stop = next(&["bf_clonk", "bf_up_break", "bf_up_end"]).unwrap_or(t + 3.0 * b);
                let climb = [
                    (0usize, 2u8, 12),
                    (4, 3, 12),
                    (0, 4, 24),
                    (4, 3, 12),
                    (0, 4, 24),
                    (2, 5, 24),
                ];
                for (i, (n, h, up)) in climb.into_iter().enumerate() {
                    let at = d.ctx.q16(t + (0.75 + 0.5 * i as f64) * b);
                    if at + 0.1 > stop {
                        break;
                    }
                    let note = Play {
                        technique: Technique::Harmonic(h),
                        ..Play::plain(f64::from((s[n] + up).min(79)), 0.42 * b, 0.6 + 0.07 * i as f64)
                    };
                    d.say(note, at, 0.27)?;
                }
            }
            // CLONK: every key at once on iron, a step lower each time; then the long low sway to the next post
            "bf_clonk" => {
                let n = e.i(3).clamp(0, 7);
                let s = d.steps(t, LOW)?;
                let m = s[(4 - n.min(4)) as usize];
                d.slam(m, t, 0.28)?;
                let g = 1.0 + 0.1 * n as f64;
                d.fx_at(clonk(synth::mtof(f64::from(m + 12)), seed), t, 0.24 * g, -d.pan);
                d.fx_at(synth::hat(0.05, false), t, 0.07, -d.pan);
                d.fx_at(synth::thud(0.22, 210.0, 70.0, seed + 1), t, 0.2, -d.pan);
                let to =
                    next(&["bf_clonk", "bf_gone", "bf_in", "bf_flip", "bf_up_break", "bf_up_end"]).unwrap_or(t + beat);
                let secs = (to - t - 0.1).min(1.6 * beat);
                if secs > 0.2 {
                    let sway = Play {
                        technique: Technique::Breath,
                        bend: bend(-100.0, 0.25 * secs, 0.5 * secs),
                        swell: swell(0.6, 1.0, 0.5 * secs),
                        ..Play::plain(f64::from(s[0] + 12), secs, 0.85)
                    };
                    d.say(sway, t + 0.1, 0.62)?;
                    d.fx(synth::whoosh(secs, 260.0, 1100.0, true, seed), t + 0.1, 0.06);
                }
            }
            // out of the picture: the breath goes up with it
            "bf_gone" => {
                d.fx(synth::whoosh(0.5, 900.0, 4200.0, true, seed), t, 0.06);
            }
            // the gust gets under it: a jet whistle falling, keys everywhere
            "bf_flip" => {
                let s = d.steps(t, LOW + 12)?;
                d.fx(synth::whoosh(0.45, 5200.0, 420.0, false, seed), t, 0.17);
                d.fx(synth::thud(0.12, 240.0, 90.0, seed), t + 0.05, 0.14);
                for i in 0..7 {
                    let m = s[(8.0 * rnd(seed as usize + i, 4)) as usize % 8];
                    d.click(m, t + 0.05 + 0.045 * i as f64, 0.14, d.pan * (1.0 - 0.5 * i as f64))?;
                }
            }
            // upside down, and only now do they look down: one whistle tone
            "bf_freeze" => {
                let s = d.steps(t, LOW)?;
                let to = next(&["bf_fall", "bf_up_end"]).unwrap_or(t + beat);
                let secs = (to - t).clamp(0.15, 2.0 * beat);
                let whistle = Play {
                    technique: Technique::WhistleTone,
                    vibrato: Some(Vibrato {
                        cents: 14.0,
                        hz: 6.0,
                        wait: 0.1,
                    }),
                    ..Play::plain(f64::from(s[4] + 24), secs, 0.7)
                };
                d.say(whistle, t, 0.36)?;
            }
            "bf_fall" => {
                let to = next(&["bf_crash", "bf_up_end"]).unwrap_or(t + 0.2);
                let secs = (to - t).max(0.12);
                d.fx(synth::whoosh(secs + 0.03, 3800.0, 500.0, false, seed), t, 0.2);
            }
            // the biggest pop but one
            "bf_crash" => {
                d.pop(t, 1.5)?;
                d.fx_at(synth::thud(0.8, 80.0, 26.0, seed), t, 0.34, -d.pan);
                d.fx_at(synth::crash(1.1), t, 0.08, -d.pan);
            }
            // dignity restored: three clicks up, and one short plain note
            "bf_land" => {
                let s = d.steps(t, LOW)?;
                for (i, m) in [s[2], s[4], s[7]].into_iter().enumerate() {
                    d.click(m, t + 0.125 * beat * i as f64, 0.18, d.pan)?;
                }
                let bow = Play::plain(f64::from(s[0] + 12), 0.4 * beat, 0.6);
                d.say(bow, t + 0.5 * beat, 0.26)?;
            }
            "bf_up_break" => {
                let s = d.steps(t, LOW)?;
                let sag = Play {
                    technique: Technique::Breath,
                    bend: bend(-400.0, 0.02, 0.3),
                    swell: swell(1.0, 0.15, 0.4),
                    ..Play::plain(f64::from(s[4]), 0.36, 0.7)
                };
                d.say(sag, t, 0.24)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// ONE DROP's sounds.
    fn storm(d: &mut Desk, mine: &[&Event], j: usize, beat: f64) -> Played {
        let e = mine[j];
        let t = e.t;
        let seed = seed_at(t);
        let next = |kinds: &[&str]| {
            mine[j + 1..]
                .iter()
                .find(|n| kinds.contains(&n.kind.as_str()))
                .map(|n| n.t)
        };
        match e.kind.as_str() {
            // the low note dies into breath
            "bf_low" => {
                let s = d.steps(t, LOW)?;
                let b = e.f(5).max(0.1);
                let last = next(&["bf_plip", "bf_low_end"]).unwrap_or(t + 2.5 * b) - t;
                let secs = (last - 0.35 * b).max(0.3);
                let low = Play {
                    swell: swell(1.0, 0.15, secs),
                    ..Play::plain(f64::from(s[0]), secs, 0.8)
                };
                d.say(low, t + 0.2 * b, 0.34)?;
                let air = Play {
                    technique: Technique::AirTone,
                    swell: swell(0.2, 0.9, 0.7 * secs),
                    ..Play::plain(f64::from(s[0]), secs, 0.6)
                };
                d.say(air, t + 0.2 * b, 0.1)?;
            }
            // PLIP
            "bf_plip" => {
                let s = d.steps(t, LOW + 24)?;
                d.fx(bubble(980.0, 0.07), t, 0.3);
                d.fx(synth::chime(f64::from(s[4] + 12), 0.5), t + 0.05, 0.06);
                d.click(s[4], t, 0.16, d.pan)?;
            }
            "bf_tap" => {
                let s = d.steps(t, LOW + 12)?;
                d.click(s[7], t, 0.2, d.pan)?;
            }
            // the crowd's umbrellas open all the way round; the wind gets up
            "bf_sky" => {
                let s = d.steps(t, LOW)?;
                let to = next(&["bf_wall", "bf_low_end"]).unwrap_or(t + beat);
                let n = (((to - t) / (0.125 * beat)) as usize).min(24);
                for i in 0..n {
                    let at = t + 0.125 * beat * i as f64;
                    let round = dmath::sin(TAU * i as f64 / 12.0) * 0.85;
                    let m = s[[0usize, 4, 2, 6][i % 4]] + 12;
                    d.click(m, at, 0.1 + 0.05 * rnd(i, 2), round)?;
                    d.fx_at(synth::thud(0.07, 200.0, 90.0, seed + i as u64), at, 0.05, round);
                }
                let wind = Play {
                    technique: Technique::AirTone,
                    swell: swell(0.3, 1.1, to - t),
                    ..Play::plain(f64::from(s[0] + 12), (to - t).max(0.2), 0.9)
                };
                d.say(wind, t, 0.16)?;
                // the first clap of thunder
                d.fx(synth::thud(1.0, 62.0, 30.0, seed), t, 0.2);
            }
            // the wall comes across: thunder under it, on 1 then on 5, growing until the canopies shut
            "bf_wall" => {
                let to = next(&["bf_spokes", "bf_low_end"]).unwrap_or(t + 4.0 * beat);
                let half = 0.5 * (to - t);
                if half > 0.2 {
                    for (i, (n, g)) in [(0usize, 0.3), (4, 0.4)].into_iter().enumerate() {
                        let at = t + half * i as f64;
                        let s = d.steps(at, LOW)?;
                        let roll = Play {
                            technique: Technique::Flutter,
                            swell: swell(0.5, 1.2, half),
                            tie: i == 0,
                            ..Play::plain(f64::from(s[n]), half, 1.0)
                        };
                        d.say(roll, at, g)?;
                    }
                    let gale = synth::whoosh(to - t, 200.0, 1300.0, true, seed);
                    d.fx_at(gale, t, 0.13, 0.0);
                }
                d.pop(t, 0.9)?;
            }
            // batted along it, or into the ropes: a ram a blow, 1 3 5
            "bf_slam" => {
                let s = d.steps(t, LOW)?;
                let m = s[[0usize, 2, 4][e.i(3).rem_euclid(3) as usize]];
                d.ram(m - 12, t, 0.6)?;
                d.slam(m, t, 0.2)?;
                d.fx_at(synth::thud(0.35, 120.0, 38.0, seed), t, 0.28, -d.pan);
                d.fx_at(synth::whoosh(0.2, 600.0, 3000.0, true, seed), t - 0.03, 0.1, -d.pan);
            }
            // the wind turns
            "bf_over" => {
                let s = d.steps(t, LOW)?;
                let jet = Play {
                    technique: Technique::JetWhistle,
                    ..Play::plain(f64::from(s[0]), 0.7 * beat, 1.0)
                };
                d.say(jet, t, 0.22)?;
            }
            // round the enemy, down to the middle
            "bf_curl" => {
                let to = next(&["bf_spokes", "bf_low_end"]).unwrap_or(t + beat);
                let step = ((to - t) / 4.0).clamp(0.05, 0.5);
                let s = d.steps(t, LOW)?;
                for (i, n) in [4usize, 3, 2, 1].into_iter().enumerate() {
                    let fall = Play {
                        slur_from: (i > 0).then(|| f64::from(s[[4usize, 4, 3, 2][i]] + 12)),
                        tie: i < 3,
                        ..Play::plain(f64::from(s[n] + 12), step, 0.9)
                    };
                    d.say(fall, t + step * i as f64, 0.28)?;
                }
            }
            // the points in the floor, and a huge breath in
            "bf_spokes" => {
                let s = d.steps(t, LOW)?;
                for i in 0..8 {
                    let at = t + 0.024 * i as f64;
                    let round = dmath::sin(TAU * i as f64 / 8.0) * 0.6;
                    d.click(s[i % 5], at, 0.2, round)?;
                    d.fx_at(synth::thud(0.05, 420.0, 170.0, seed + i as u64), at, 0.09, round);
                }
                let to = next(&["bf_hush", "bf_low_end"]).unwrap_or(t + beat);
                let breath = Play {
                    technique: Technique::AirTone,
                    swell: swell(0.15, 1.3, to - t),
                    mute: Mute::Choked,
                    ..Play::plain(f64::from(s[0] + 24), (to - t).max(0.2), 1.0)
                };
                d.say(breath, t + 0.05, 0.3)?;
            }
            // eight pops at once
            "bf_bloom" => {
                let s = d.steps(t, LOW)?;
                for i in 0..8 {
                    let round = dmath::sin(TAU * i as f64 / 8.0) * 0.6;
                    let ram = Play {
                        technique: Technique::Slap,
                        ..Play::plain(f64::from(s[[0usize, 4, 2, 7][i % 4]] - 12), 0.2, 1.0)
                    };
                    d.say_at(ram, t + 0.0075 * i as f64, 0.4, round)?;
                }
                d.pop(t, 1.7)?;
                d.fx(synth::thud(1.1, 70.0, 22.0, seed), t, 0.4);
                d.fx(synth::crash(1.6), t, 0.1);
                let top = Play {
                    accent: 1.0,
                    swell: swell(1.2, 0.5, 0.6 * beat),
                    ..Play::plain(f64::from(s[7] + 12), 0.6 * beat, 1.0)
                };
                d.say(top, t, 0.34)?;
            }
            // the sun: its first long plain note
            "bf_down" => {
                let s = d.steps(t, LOW)?;
                let long = Play {
                    scoop: bend(-100.0, 0.0, 0.12),
                    swell: swell(0.7, 1.0, beat),
                    vibrato: Some(Vibrato {
                        cents: 16.0,
                        hz: 4.8,
                        wait: 1.5 * beat,
                    }),
                    ..Play::plain(f64::from(s[0] + 12), 3.4 * beat, 0.7)
                };
                d.say(long, t + 0.1 * beat, 0.32)?;
            }
            _ => {}
        }
        Ok(())
    }
}

impl Sound for BassFluteSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.4
    }

    fn send(&self) -> f64 {
        0.26
    }

    fn band(&self) -> (f64, f64) {
        (110.0, 2400.0)
    }

    /// Its name on the card: the canopy opens.
    fn title_blast(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t: f64) -> Played {
        // (a frame late: the video loops from a quiet end to here, and a pop on its first sample is a step)
        let t = t + 0.03;
        let mut d = self.desk(ctx, mix);
        let s = d.steps(t, LOW)?;
        d.pop(t, 0.9)?;
        let note = Play {
            swell: swell(1.1, 0.4, 0.6),
            ..Play::plain(f64::from(s[4] + 12), 0.6, 0.9)
        };
        d.say(note, t, 0.3)
    }

    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let (beat, t_ko) = (ctx.show.grid.beat, ctx.show.t_ko);
        let mine = self.mine(ctx);
        let mut d = self.desk(ctx, mix);
        BassFluteSound::weather(&mut d, &mine, t_ko);
        for j in 0..mine.len() {
            BassFluteSound::hook(&mut d, &mine, j, beat)?;
            BassFluteSound::cloud(&mut d, &mine, j, beat)?;
            BassFluteSound::flight(&mut d, &mine, j, beat)?;
            BassFluteSound::storm(&mut d, &mine, j, beat)?;
        }
        Ok(())
    }

    /// The two silences, and the moment before a BIG POP.
    fn give_way(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let dips = dips(&self.mine(ctx), ctx.show.t_ko);
        self.desk(ctx, mix).hush(&dips);
        Ok(())
    }

    /// It lost: the keys patter down, and the last of its breath sinks away.
    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let t = ctx.show.t_hs;
        let mut d = self.desk(ctx, mix);
        let s = d.steps(t, LOW)?;
        let sink = Play {
            technique: Technique::Breath,
            bend: bend(-500.0, 0.15, 0.7),
            swell: swell(1.0, 0.05, 0.9),
            ..Play::plain(f64::from(s[4]), 0.85, 0.8)
        };
        d.say(sink, t, 0.36)?;
        let mut at = t + 0.05;
        for i in 0..14 {
            let m = s[7 - (i / 2).min(7)] + if i % 2 == 0 { 12 } else { 0 };
            d.click(m, at, 0.26 * (1.0 - 0.05 * i as f64), 0.7 * (rnd(i, 1) - 0.5))?;
            at += 0.035 + 0.012 * i as f64;
        }
        Ok(())
    }

    /// It won: 5 3 1, plain, slurred, and one key put back.
    fn stinger(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, tw: f64) -> Played {
        let beat = ctx.show.grid.beat;
        let mut d = self.desk(ctx, mix);
        let s = d.steps(tw, LOW + 12)?;
        let line = [(4usize, 0.0, 1.0), (2, 1.0, 1.0), (0, 2.0, 2.2)];
        for (i, (n, at, len)) in line.into_iter().enumerate() {
            let note = Play {
                slur_from: (i > 0).then(|| f64::from(s[line[i - 1].0])),
                tie: i < 2,
                ..Play::plain(f64::from(s[n]), len * beat, 0.8)
            };
            d.say(note, tw + at * beat, 0.34)?;
        }
        d.click(s[7], tw + 4.5 * beat, 0.3, d.pan)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The band goes down for the freeze and is all gone for the hush; outside them it is untouched.
    #[test]
    fn the_band_gives_way_in_the_silences() {
        let d = Dip {
            a: 10.0,
            z: 10.4,
            to: 0.0,
            go: 0.1,
            back: 0.02,
        };
        for (t, g) in [(9.9, 1.0), (10.05, 0.5), (10.2, 0.0), (10.41, 0.5), (10.5, 1.0)] {
            assert!((d.gain(t) - g).abs() < 1e-9, "{t}: {}", d.gain(t));
        }
    }

    /// The rain has no edge to click, and the bubble and the clonk die away.
    #[test]
    fn its_own_noises_begin_and_end_at_nothing() {
        for x in [rain(0.6, 3, true), rain(0.6, 3, false), bubble(700.0, 0.06)] {
            let peak = x.iter().fold(0.0f64, |a, v| a.max(v.abs()));
            assert!(peak > 0.05 && x.iter().all(|v| v.is_finite()));
            assert!(x[0].abs() < 0.02 * peak && x[x.len() - 1].abs() < 0.02 * peak);
        }
        let c = clonk(220.0, 5);
        assert!(c[c.len() - 1].abs() < 0.01);
    }
}
