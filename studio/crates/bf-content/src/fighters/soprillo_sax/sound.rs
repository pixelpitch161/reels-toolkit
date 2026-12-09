//! SOPRILLO SAX's part in the score: every move of its fight plays a note or a noise (the events of
//! `bf_sim::brain::soprillo`), on its own voice (`voice.rs`: the soprano's cone at half the length, an octave up).
//! RUN RINGS runs a scale round as it runs, the teleport is an octave flick, a rope twangs it back, YOUR OWN SIZE
//! slides the enemy down, SMALL WORLD ratchets shut, and 33 CENTIMETRES pips at every rope until the tally goes off.

use bf_core::harmony::HarmonyError;
use bf_core::py::{py_max, round_nd};
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError, Samples};
use bf_sound::synth;
use bf_sound::traits::{Bed, Played, Sound};

/// The name the part's errors carry.
const H: &str = "SOPRILLO SAX";

/// The bottom of its line and of its special notes, and the top note it is asked for (its register is the A flat
/// over middle C to the B flat two octaves up; the very top is left to the written part).
const LINE: i32 = 70;
const HIGH: i32 = 77;
const TOP: i32 = 91;

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// SOPRILLO SAX's part.
#[derive(Clone, Copy, Debug)]
pub struct SoprilloSaxSound {
    k: usize,
}

impl SoprilloSaxSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> SoprilloSaxSound {
        SoprilloSaxSound { k }
    }

    fn pan(&self) -> f64 {
        if self.k == 0 { -0.12 } else { 0.12 }
    }

    /// A note of its voice held for `secs`.
    fn note(&self, ctx: &MusicCtx, m: i32, secs: f64, vel: f64) -> Samples {
        let dur = round_nd(py_max(0.05, secs), 3);
        let x = ctx.note(
            &ctx.cfg[self.k].pp,
            f64::from(m.min(TOP)),
            dur,
            round_nd(dur + 0.25, 2),
            round_nd(vel, 1),
        )?;
        Ok(x.to_vec())
    }

    /// The chord's tones at `t` from `lo` to the top (never empty: the root above `lo` stands in).
    fn tones(&self, ctx: &MusicCtx, t: f64, lo: i32) -> Result<Vec<i32>, MusicError> {
        let ch = ctx.harmony.chord_at(t);
        let v = ctx.harmony.chord_tones(lo, TOP, ch).map_err(bad)?;
        if v.is_empty() {
            return Ok(vec![ctx.harmony.root_above(ch, lo).map_err(bad)?]);
        }
        Ok(v)
    }

    /// One note of its own, placed.
    #[allow(clippy::too_many_arguments)]
    fn play_note(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str, t: f64, m: i32, secs: f64, gain: f64) -> Played {
        let x = self.note(ctx, m, secs, 0.9)?;
        mix.place(bus, &Sig::Mono(x), t, gain, self.pan());
        Ok(())
    }

    /// A run of quick notes from the list `ms`, one every `gap` seconds.
    #[allow(clippy::too_many_arguments)]
    fn run(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str, t: f64, ms: &[i32], gap: f64, gain: f64) -> Played {
        for (j, &m) in ms.iter().enumerate() {
            self.play_note(ctx, mix, bus, t + gap * j as f64, m, gap * 0.9, gain)?;
        }
        Ok(())
    }

    /// A small hard tick (a key clack), a zip of air, and a small thump.
    fn tick(&self, mix: &mut Mix, t: f64, gain: f64) {
        mix.place("fx", &Sig::Mono(synth::hat(0.03, false)), t, gain, self.pan());
    }

    fn zip(&self, mix: &mut Mix, t: f64, secs: f64, rise: bool, gain: f64) {
        let x = synth::whoosh(secs.max(0.06), 1800.0, 7000.0, rise, seed_at(t));
        mix.place("fx", &Sig::Mono(x), t, gain, self.pan());
    }

    fn thump(&self, mix: &mut Mix, t: f64, gain: f64) {
        mix.place(
            "fx",
            &Sig::Mono(synth::thud(0.14, 260.0, 90.0, seed_at(t))),
            t,
            gain,
            self.pan(),
        );
    }
}

impl Sound for SoprilloSaxSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.1
    }

    fn send(&self) -> f64 {
        0.3
    }

    /// Over everything.
    fn band(&self) -> (f64, f64) {
        (600.0, 9000.0)
    }

    #[allow(clippy::too_many_lines)]
    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let k = self.k;
        let (bus, pan) = (self.bus(ctx), self.pan());
        let grid = &ctx.show.grid;
        let (beat, t_ko, t0) = (grid.beat, ctx.show.t_ko, grid.t_fight);
        // its line: two quick chord tones on every beat (the composer's part takes its place when it writes one)
        if !ctx.writes(self.name(ctx)) {
            let mut n = 0usize;
            while t0 + n as f64 * beat < t_ko {
                let t = t0 + n as f64 * beat;
                let ms = self.tones(ctx, t, LINE)?;
                self.play_note(ctx, mix, &bus, t, ms[n % ms.len()], 0.3 * beat, 0.12)?;
                self.play_note(ctx, mix, &bus, t + 0.5 * beat, ms[(n + 1) % ms.len()], 0.2 * beat, 0.09)?;
                n += 1;
            }
        }
        let mine = ctx
            .rec
            .events
            .iter()
            .take_while(|e| e.t <= t_ko + 0.01)
            .filter(|e| e.who() == Some(k));
        for e in mine {
            let t = e.t;
            let seed = seed_at(t);
            let ms = self.tones(ctx, ctx.q16(t), HIGH)?;
            let (lo, hi) = (ms[0], *ms.last().unwrap_or(&TOP));
            let mid = ms[ms.len() / 2];
            match e.kind.as_str() {
                // the teleport: the air closes behind it, and the octave key flicks the note up where it lands
                "fx_blink" => {
                    self.zip(mix, t, 0.09, true, 0.09);
                    let x = super::voice::chirp(f64::from((lo + 12).min(TOP)), 0.09, 0.85, -12.0, seed);
                    mix.place(&bus, &Sig::Mono(x), t, 0.15, pan);
                }
                // RUN RINGS: a scale that runs round as it runs, and the ring snaps shut
                "fx_lap" => {
                    self.zip(mix, t, 0.2, true, 0.07);
                }
                "fx_lap_pt" => {
                    // every fourth point of the line it draws is a step of the scale
                    let n = (t / 0.035).round() as i64;
                    if n.rem_euclid(4) == 0 {
                        let step = (n / 4).rem_euclid(ms.len() as i64 * 2) as usize;
                        let m = if step < ms.len() {
                            ms[step]
                        } else {
                            ms[2 * ms.len() - 1 - step]
                        };
                        self.play_note(ctx, mix, &bus, t, m, 0.1, 0.13)?;
                    }
                }
                "ring_snap" => {
                    let hit = e.i(6) == 1;
                    mix.place("fx", &Sig::Mono(synth::clap()), t, if hit { 0.2 } else { 0.08 }, pan);
                    if hit {
                        self.play_note(ctx, mix, &bus, t, hi, 0.35, 0.34)?;
                        self.thump(mix, t, 0.3);
                    }
                }
                "ring_break" => self.tick(mix, t, 0.1),
                // COMES RIGHT BACK: the rope twangs and it squeals back in
                "spring" => {
                    mix.place("fx", &Sig::Mono(synth::pluck(45.0, 0.4)), t, 0.24, pan);
                    self.run(ctx, mix, &bus, t, &[lo, mid, hi], 0.05, 0.26)?;
                    self.zip(mix, t, 0.3, true, 0.14);
                }
                // YOUR OWN SIZE: it draws itself up on one rising note, and the enemy comes down a slide
                "fx_shrink" => {
                    let secs = e.f(3);
                    self.run(ctx, mix, &bus, t, &[lo, mid, hi], secs / 3.0, 0.2)?;
                }
                "shrink" => {
                    if e.i(3) == 1 {
                        let down: Vec<i32> = (0..8).map(|j| hi - j * 2).collect();
                        self.run(ctx, mix, &bus, t, &down, 0.04, 0.24)?;
                        mix.place("fx", &Sig::Mono(synth::chime(100.0, 0.3)), t, 0.1, pan);
                    } else {
                        self.tick(mix, t, 0.12);
                    }
                }
                "shrink_end" => {
                    let up: Vec<i32> = (0..5).map(|j| lo + j * 2).collect();
                    self.run(ctx, mix, &bus, t, &up, 0.04, 0.14)?;
                }
                // 33 CENTIMETRES: a squeak as it shrinks, a pip at every rope, a step up the scale for every mark
                // of the tally, and the tally going off
                "tiny" => {
                    let up: Vec<i32> = (0..6).map(|j| mid + j * 2).collect();
                    self.run(ctx, mix, &bus, t, &up, 0.03, 0.22)?;
                    self.zip(mix, t, 0.2, true, 0.12);
                }
                "fx_zip" => {
                    let n = (t / 0.11) as usize;
                    self.play_note(ctx, mix, &bus, t, ms[n % ms.len()], 0.07, 0.2)?;
                    self.tick(mix, t, 0.1);
                }
                "tiny_end" => {
                    self.play_note(ctx, mix, &bus, t, lo, 0.2, 0.2)?;
                    self.thump(mix, t, 0.14);
                }
                // SMALL WORLD: the ropes ratchet in click by click and thud shut; a live rope cracks; they twang out
                "world" => {
                    let close = e.f(3);
                    for i in 0..6 {
                        self.tick(mix, t + close * f64::from(i) / 6.0, 0.1 + 0.02 * f64::from(i));
                    }
                    self.zip(mix, t, close, false, 0.14);
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::thud(0.25, 160.0, 50.0, seed)),
                        t + close,
                        0.3,
                        pan,
                    );
                    self.play_note(ctx, mix, &bus, t + close, lo, 0.3, 0.24)?;
                }
                "world_squeeze" => {
                    self.thump(mix, t, 0.3);
                    self.play_note(ctx, mix, &bus, t, hi, 0.15, 0.26)?;
                }
                "world_zap" => {
                    mix.place("fx", &Sig::Mono(synth::snare(0.05)), t, 0.12, pan);
                    mix.place("fx", &Sig::Mono(synth::chime(98.0, 0.1)), t, 0.06, pan);
                }
                "world_end" => {
                    mix.place("fx", &Sig::Mono(synth::pluck(45.0, 0.4)), t, 0.2, pan);
                    self.zip(mix, t, 0.2, true, 0.12);
                }
                "mark" => {
                    let n = e.i(3).min(16) as f64;
                    mix.place("fx", &Sig::Mono(synth::chime(72.0 + n, 0.08)), t, 0.06, pan);
                }
                "marks_pop" => {
                    let n = e.i(5).min(16) as f64;
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::kick(1.0, 0.3, 120.0, 40.0)),
                        t,
                        0.3 + 0.015 * n,
                        pan,
                    );
                    mix.place("fx", &Sig::Mono(synth::crash(0.6)), t, 0.06 + 0.004 * n, pan);
                    self.play_note(ctx, mix, &bus, t, hi, 0.4, 0.32)?;
                }
                _ => {}
            }
        }
        // its small hits (the teleport's cut, a pass of the speck, a clip on a lap of SMALL WORLD): a short high stab
        let hits = ctx
            .rec
            .events
            .iter()
            .take_while(|e| e.t <= t_ko + 0.01)
            .filter(|e| e.kind == "hit" && e.who() == Some(k));
        for e in hits {
            let kind = e.s(7);
            if kind == "jab" || kind == "zip" || kind == "orbit" {
                let ms = self.tones(ctx, ctx.q16(e.t), HIGH)?;
                let n = (e.t / 0.13) as usize;
                self.play_note(ctx, mix, &bus, e.t, ms[n % ms.len()], 0.09, 0.24)?;
            }
        }
        Ok(())
    }

    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let bus = self.bus(ctx);
        let t_hs = ctx.show.t_hs;
        for j in 0..6 {
            let m = TOP - 3 * j;
            let x = self.note(ctx, m, 0.08, 0.8)?;
            mix.place(&bus, &Sig::Mono(x), t_hs + 0.07 * f64::from(j), 0.2, self.pan());
        }
        Ok(())
    }
}
