//! SUB-CONTRABASS SAX's part in the score while it is on the try-out workbench: every move of every try-out
//! plays a note or a noise (the events of `bf_sim::brain::subsax`). Its notes are BASS SAX's reed an octave under
//! that horn (`bass_sax::voice::honk` and `slap` at MIDI 20 to 34: the real horn's lowest note is the A flat at
//! MIDI 20, about 26 Hz), doubled an octave up quietly so a small speaker still has something to play. Its own
//! voice is built with the fighter.

use bf_core::harmony::HarmonyError;
use bf_core::py::{py_max, round_nd};
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError, Samples};
use bf_sound::synth;
use bf_sound::traits::{Bed, Played, Sound};

use crate::fighters::bass_sax::voice;

/// The name the part's errors carry.
const H: &str = "SUB-CONTRABASS SAX";

/// The lowest note of its line as the borrowed voice plays it, and of its own low notes.
const LINE: i32 = 32;
const LOW: i32 = 20;

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// SUB-CONTRABASS SAX's part.
#[derive(Clone, Copy, Debug)]
pub struct SubContrabassSaxSound {
    k: usize,
}

impl SubContrabassSaxSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> SubContrabassSaxSound {
        SubContrabassSaxSound { k }
    }

    fn pan(&self) -> f64 {
        if self.k == 0 { -0.12 } else { 0.12 }
    }

    /// A note of the borrowed voice held for `secs`.
    fn note(&self, ctx: &MusicCtx, m: i32, secs: f64, vel: f64) -> Samples {
        let dur = round_nd(py_max(0.1, secs), 3);
        let x = ctx.note(
            &ctx.cfg[self.k].pp,
            f64::from(m),
            dur,
            round_nd(dur + 0.3, 2),
            round_nd(vel, 1),
        )?;
        Ok(x.to_vec())
    }

    /// The chord's root at `t`, from `lo` up.
    fn root(&self, ctx: &MusicCtx, t: f64, lo: i32) -> Result<i32, MusicError> {
        ctx.harmony.root_above(ctx.harmony.chord_at(t), lo).map_err(bad)
    }

    /// One of its own low notes: a growled honk at `m` with the octave above it, sliding in from `bend` semitones
    /// off over `over` seconds.
    #[allow(clippy::too_many_arguments)]
    fn low(&self, mix: &mut Mix, bus: &str, t: f64, m: i32, secs: f64, gain: f64, bend: f64, over: f64) {
        let (pan, seed) = (self.pan(), seed_at(t));
        let x = voice::honk(f64::from(m), secs, 1.0, bend, over, seed);
        mix.place(bus, &Sig::Mono(x), t, gain, pan);
        let up = voice::honk(f64::from(m + 12), secs, 0.8, bend, over, seed + 1);
        mix.place(bus, &Sig::Mono(up), t, gain * 0.45, pan);
    }

    /// A thing as heavy as the horn meets the floor.
    fn boom(&self, mix: &mut Mix, t: f64, gain: f64) {
        let pan = self.pan();
        mix.place("fx", &Sig::Mono(synth::kick(0.9, 0.32, 95.0, 34.0)), t, gain, pan);
        mix.place(
            "fx",
            &Sig::Mono(synth::thud(0.3, 150.0, 48.0, seed_at(t))),
            t,
            gain * 0.7,
            pan,
        );
    }
}

impl Sound for SubContrabassSaxSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.5
    }

    fn send(&self) -> f64 {
        0.2
    }

    /// Under everything.
    fn band(&self) -> (f64, f64) {
        (25.0, 400.0)
    }

    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let k = self.k;
        let (bus, pan) = (self.bus(ctx), self.pan());
        let grid = &ctx.show.grid;
        let (beat, t_ko, t0) = (grid.beat, ctx.show.t_ko, grid.t_fight);
        // its line: the root, one long note every two beats (the composer's part takes its place when it writes one)
        if !ctx.writes(self.name(ctx)) {
            let mut n = 0.0;
            while t0 + n * 2.0 * beat < t_ko {
                let t = t0 + n * 2.0 * beat;
                let m = self.root(ctx, t, LINE)?;
                mix.place(&bus, &Sig::Mono(self.note(ctx, m, 1.6 * beat, 0.8)?), t, 0.2, pan);
                n += 1.0;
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
            let low = self.root(ctx, ctx.q16(t), LOW)?;
            match e.kind.as_str() {
                // 26 HERTZ: the breath in, then a honk for every wavefront, each a step lower
                "fx_aim" => {
                    let x = synth::whoosh(e.f(7).max(0.1), 120.0, 900.0, true, seed);
                    mix.place("fx", &Sig::Mono(x), t, 0.1, pan);
                }
                "fx_front" => {
                    let step = [0, 0, -2, -5][(e.i(9).rem_euclid(4)) as usize];
                    self.low(mix, &bus, t, low + 12 + step, 0.2, 0.3, 0.0, 0.0);
                    mix.place("fx", &Sig::Mono(synth::thud(0.16, 90.0, 40.0, seed)), t, 0.14, pan);
                }
                // FAULT LINE: the floor tears, then it erupts
                "crack" => {
                    let run = e.f(4);
                    let x = synth::whoosh(run.max(0.1), 200.0, 2400.0, false, seed);
                    mix.place("fx", &Sig::Mono(x), t - run, 0.16, pan);
                    self.low(mix, &bus, t - run, low + 12, run, 0.26, 7.0, run);
                    mix.place("fx", &Sig::Mono(synth::hat(0.05, false)), t, 0.08, pan);
                }
                "erupt" => {
                    self.boom(mix, t, 0.3);
                    self.low(mix, &bus, t, low, 0.3, 0.36, 0.0, 0.0);
                    mix.place("fx", &Sig::Mono(synth::crash(0.5)), t, 0.07, pan);
                }
                // TIMBER: the tower creaks up, and comes down
                "fx_timber" => {
                    let rise = e.f(4);
                    self.low(mix, &bus, t, low + 12, rise, 0.26, -12.0, rise);
                    let x = synth::whoosh((e.f(5) - e.f(4)).max(0.08), 300.0, 1500.0, false, seed);
                    mix.place("fx", &Sig::Mono(x), t + e.f(4), 0.14, pan);
                }
                "timber" => {
                    self.boom(mix, t, 0.42);
                    self.low(mix, &bus, t, low, 0.45, 0.4, 5.0, 0.12);
                    mix.place(
                        &bus,
                        &Sig::Mono(voice::slap(f64::from(low + 24), 1.0, seed)),
                        t,
                        0.2,
                        pan,
                    );
                    mix.place("fx", &Sig::Mono(synth::crash(0.7)), t, 0.08, pan);
                }
                // a footfall: a slap-tongue thump (bigger for the record breaker)
                "fx_step" => {
                    let big = e.f(6) > 1.4;
                    let g = if big { 0.3 } else { 0.16 };
                    mix.place("fx", &Sig::Mono(synth::thud(0.16, 120.0, 46.0, seed)), t, g, pan);
                    let m = low + if e.i(5) == 0 { 12 } else { 19 };
                    mix.place(&bus, &Sig::Mono(voice::slap(f64::from(m), 0.9, seed)), t, g * 1.3, pan);
                }
                // the long breath in
                "fx_air" if e.i(3) == 1 => {
                    let x = synth::whoosh(e.f(4).max(0.1), 90.0, 700.0, true, seed);
                    mix.place("fx", &Sig::Mono(x), t, 0.12, pan);
                }
                // a knock it does not feel: a clank of its tubing
                "shrug" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.08, 420.0, 200.0, seed)), t, 0.14, pan);
                    mix.place("fx", &Sig::Mono(synth::chime(f64::from(low + 48), 0.25)), t, 0.06, pan);
                }
                // the ropes hum on its note, and bite
                "fx_hum" => {
                    let x = self.note(ctx, self.root(ctx, ctx.q16(t), LINE)? + 7, e.f(3), 0.5)?;
                    mix.place(&bus, &Sig::Mono(x), t, 0.1, pan);
                }
                "hum_hit" => {
                    mix.place(
                        &bus,
                        &Sig::Mono(voice::slap(f64::from(low + 31), 1.0, seed)),
                        t,
                        0.26,
                        pan,
                    );
                    mix.place("fx", &Sig::Mono(synth::chime(f64::from(low + 43), 0.3)), t, 0.09, pan);
                }
                // OCTAVE DOWN: a honk that slides down an octave, and stays there
                "fx_octave" => {
                    let wind = e.f(3);
                    self.low(mix, &bus, t, low + 12, wind, 0.3, 12.0, wind);
                }
                "octave" => {
                    self.low(mix, &bus, t, low, 0.9, 0.36, 0.0, 0.0);
                    mix.place("fx", &Sig::Mono(synth::thud(0.25, 80.0, 30.0, seed)), t, 0.2, pan);
                }
                // 13 METRES: one note as low as the horn goes, for as long as the floor shakes
                "far" => {
                    let secs = e.f(3);
                    self.low(mix, &bus, t, LOW, secs, 0.3, 0.0, 0.0);
                    let mut n = 0.0;
                    while n * 0.5 * beat < secs {
                        let x = synth::thud(0.12, 70.0, 36.0, seed + n as u64);
                        mix.place("fx", &Sig::Mono(x), t + n * 0.5 * beat, 0.1, pan);
                        n += 1.0;
                    }
                }
                // WORLD RECORD: a fanfare up the chord as it grows
                "record" => {
                    for (j, up) in [0, 7, 12].into_iter().enumerate() {
                        self.low(mix, &bus, t + 0.12 * j as f64, low + 12 + up, 0.22, 0.3, 0.0, 0.0);
                    }
                    mix.place("fx", &Sig::Mono(synth::crash(0.8)), t, 0.07, pan);
                }
                "record_end" => {
                    self.low(mix, &bus, t, low + 12, 0.3, 0.22, 7.0, 0.3);
                }
                // PATENT DRAWING: a pen scratches each outline in, and it is stamped
                "patent" => {
                    let secs = e.f(7);
                    let x = synth::whoosh(secs.max(0.1), 1800.0, 5200.0, true, seed);
                    mix.place("fx", &Sig::Mono(x), t, 0.05, pan);
                    mix.place("fx", &Sig::Mono(synth::hat(0.03, false)), t, 0.09, pan);
                }
                "patent_lock" => {
                    mix.place("fx", &Sig::Mono(synth::chime(f64::from(low + 55), 0.12)), t, 0.07, pan);
                }
                "patent_built" => {
                    self.low(
                        mix,
                        &bus,
                        t,
                        low + 12 + [0, 3, 7][(e.i(3).rem_euclid(3)) as usize],
                        0.25,
                        0.32,
                        0.0,
                        0.0,
                    );
                    mix.place("fx", &Sig::Mono(synth::thud(0.2, 140.0, 50.0, seed)), t, 0.24, pan);
                }
                // 164 YEARS: a growl that climbs for the whole count, a tick for every half beat, and the note itself
                "years" => {
                    let secs = e.f(3);
                    self.low(mix, &bus, t, low + 12, secs, 0.24, -12.0, secs);
                    let mut n = 0.0;
                    while n * 0.5 * beat < secs - 1e-6 {
                        let m = f64::from(low + 60) + n;
                        mix.place("fx", &Sig::Mono(synth::chime(m, 0.08)), t + n * 0.5 * beat, 0.05, pan);
                        n += 1.0;
                    }
                }
                "built" => {
                    self.boom(mix, t, 0.5);
                    self.low(mix, &bus, t, low, 1.1, 0.46, 0.0, 0.0);
                    mix.place("fx", &Sig::Mono(synth::crash(1.0)), t, 0.1, pan);
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let bus = self.bus(ctx);
        let t_hs = ctx.show.t_hs;
        for j in 0..4 {
            let m = LINE + 12 - 4 * j;
            let x = voice::slap(f64::from(m), 0.9, 11 + j as u64);
            mix.place(&bus, &Sig::Mono(x), t_hs + 0.1 * f64::from(j), 0.24, self.pan());
        }
        self.low(mix, &bus, t_hs + 0.4, LOW + 2, 0.8, 0.3, 5.0, 0.6);
        Ok(())
    }
}
