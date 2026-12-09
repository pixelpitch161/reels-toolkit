//! SOPRILLO SAX's part in the score while it is on the try-out workbench: every move of every try-out plays a note
//! or a noise (the events of `bf_sim::brain::soprillo`). Its notes are SOPRANO SAX's reed at the top of that
//! horn's register, where the two instruments overlap (the soprillo sounds an octave above the soprano; its own
//! voice, and its own top octave, are built with the fighter).

use bf_core::harmony::HarmonyError;
use bf_core::py::{py_max, round_nd};
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError, Samples};
use bf_sound::synth;
use bf_sound::traits::{Bed, Played, Sound};

/// The name the part's errors carry.
const H: &str = "SOPRILLO SAX";

/// The bottom of its line and of its special notes, and the top note the borrowed voice is asked for.
const LINE: i32 = 70;
const HIGH: i32 = 76;
const TOP: i32 = 88;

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

    /// A note of the borrowed voice held for `secs`.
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
                // EARWORM: it zips in, and trills into the ear for as long as it is on; a rope scrapes it off
                "latch" => {
                    let secs = e.f(5);
                    self.zip(mix, t - 0.08, 0.1, true, 0.1);
                    let gap = 0.125 * beat;
                    let mut n = 0usize;
                    while n as f64 * gap < secs - 1e-6 {
                        let m = if n.is_multiple_of(2) { hi } else { hi - 1 };
                        // the trill stops when it is thrown off
                        let off =
                            ctx.rec.events.iter().any(|o| {
                                o.kind == "unlatch" && o.who() == Some(k) && o.t > t && o.t <= t + n as f64 * gap
                            });
                        if off {
                            break;
                        }
                        self.play_note(ctx, mix, &bus, t + n as f64 * gap, m, gap, 0.2)?;
                        n += 1;
                    }
                }
                "unlatch" => match e.i(5) {
                    0 => {
                        self.play_note(ctx, mix, &bus, t, hi, 0.12, 0.3)?;
                        self.thump(mix, t, 0.2);
                    }
                    1 => {
                        // scraped off on the rope: a squawk that falls, and a twang
                        self.run(ctx, mix, &bus, t, &[hi, mid, lo], 0.05, 0.26)?;
                        mix.place("fx", &Sig::Mono(synth::pluck(52.0, 0.3)), t, 0.2, pan);
                        self.thump(mix, t, 0.24);
                    }
                    _ => {
                        self.play_note(ctx, mix, &bus, t, lo, 0.1, 0.24)?;
                        self.tick(mix, t, 0.12);
                    }
                },
                "worm_miss" => self.tick(mix, t, 0.08),
                // POCKET ROCKET: a fuse that climbs, a pop at each launch and each rope, and a flop at the end
                "fx_rocket" => {
                    let secs = e.f(3);
                    self.zip(mix, t, secs, true, 0.12);
                    let gap = secs / 6.0;
                    for j in 0..6 {
                        self.play_note(ctx, mix, &bus, t + gap * f64::from(j), lo + j, gap * 0.8, 0.14)?;
                    }
                }
                "rocket_lock" => {
                    mix.place("fx", &Sig::Mono(synth::chime(96.0, 0.1)), t, 0.07, pan);
                }
                "rocket" => {
                    let leg = e.i(6).clamp(1, 3) as usize;
                    self.play_note(ctx, mix, &bus, t, ms[(leg - 1).min(ms.len() - 1)], 0.2, 0.32)?;
                    self.zip(mix, t, 0.35, false, 0.16);
                    self.thump(mix, t, if leg == 1 { 0.26 } else { 0.18 });
                    if leg > 1 {
                        mix.place("fx", &Sig::Mono(synth::pluck(57.0, 0.25)), t, 0.14, pan);
                    }
                }
                "rocket_end" => {
                    self.run(ctx, mix, &bus, t, &[mid, lo], 0.07, 0.2)?;
                    self.thump(mix, t, 0.2);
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
                // its darts: a tick each
                "fx_dart" => {
                    self.tick(mix, t, 0.07);
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::whoosh(0.07, 2500.0, 6000.0, false, seed)),
                        t,
                        0.04,
                        pan,
                    );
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
                // EARS RINGING: a breath, a shriek on two notes a semitone apart, and a thin ringing after
                "fx_blast" => {
                    let x = synth::whoosh(e.f(3).max(0.1), 500.0, 3000.0, true, seed);
                    mix.place("fx", &Sig::Mono(x), t, 0.1, pan);
                }
                "blast" => {
                    self.play_note(ctx, mix, &bus, t, TOP, 0.45, 0.4)?;
                    self.play_note(ctx, mix, &bus, t, TOP - 1, 0.45, 0.34)?;
                    mix.place("fx", &Sig::Mono(synth::crash(0.4)), t, 0.06, pan);
                    if e.i(6) == 1 {
                        let secs = e.f(7);
                        let mut n = 0.0;
                        while n * 0.5 * beat < secs - 1e-6 {
                            let x = synth::chime(103.0, 0.4);
                            mix.place("fx", &Sig::Mono(x), t + n * 0.5 * beat, 0.035, pan);
                            n += 1.0;
                        }
                    }
                }
                // OCTAVE LEAP: a note and its octave on every take-off, and a stomp, harder each time
                "fx_crouch" => self.zip(mix, t, e.f(3), true, 0.09),
                "fx_leap" => {
                    let n = e.i(5).clamp(0, 2);
                    let m = lo + [0, 2, 4][n as usize];
                    self.play_note(ctx, mix, &bus, t, m - 12, 0.1, 0.24)?;
                    self.play_note(ctx, mix, &bus, t + 0.09, m, e.f(3) * 0.6, 0.3)?;
                }
                "stomp" => {
                    let n = e.i(7).clamp(0, 2) as f64;
                    self.thump(mix, t, 0.26 + 0.08 * n);
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::kick(0.8, 0.14, 180.0, 70.0)),
                        t,
                        0.2 + 0.07 * n,
                        pan,
                    );
                    if e.i(6) == 1 {
                        mix.place("fx", &Sig::Mono(synth::clap()), t, 0.12, pan);
                    }
                }
                // THE WHOLE FAMILY: six saxes, each a step lower and louder than the last
                "family" => {
                    self.run(ctx, mix, &bus, t, &[lo, mid, hi], 0.07, 0.2)?;
                }
                "fam_fire" => {
                    let j = e.i(4).clamp(0, 5);
                    let root = ctx
                        .harmony
                        .root_above(ctx.harmony.chord_at(ctx.q16(t)), 58)
                        .map_err(bad)?;
                    let m = [root + 24, root + 19, root + 12, root + 7, root, root][j as usize];
                    let g = 0.2 + 0.035 * j as f64;
                    self.play_note(ctx, mix, &bus, t, m, 0.3, g)?;
                    if j == 5 {
                        // the biggest: the soprano voice's low root with a thump under it
                        mix.place("fx", &Sig::Mono(synth::bass(f64::from(root - 24), 0.35)), t, 0.2, pan);
                    }
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::thud(0.12, 300.0 - 40.0 * j as f64, 80.0, seed)),
                        t,
                        0.1 + 0.03 * j as f64,
                        pan,
                    );
                }
                // 33 CENTIMETRES: a squeak as it shrinks, a pip at every rope, and a pop back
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
                // WIND-UP TOY: the key ratchets, a music box plays and runs down, and a bonk on every rope
                "toy_go" => self.zip(mix, t, 0.2, true, 0.1),
                "toy_wind" => {
                    let secs = e.f(5);
                    for i in 0..5 {
                        let ti = t + secs * f64::from(i) / 5.0;
                        self.tick(mix, ti, 0.14);
                        mix.place(
                            "fx",
                            &Sig::Mono(synth::chime(84.0 + 2.0 * f64::from(i), 0.06)),
                            ti,
                            0.05,
                            pan,
                        );
                    }
                }
                "toy" => {
                    let secs = e.f(3);
                    let (mut tn, mut gap, mut i) = (0.0, 0.5 * beat, 0usize);
                    while tn < secs - 1e-6 {
                        let tones = self.tones(ctx, ctx.q16(t + tn), HIGH)?;
                        let m = tones[(i * 2) % tones.len()];
                        mix.place(
                            "fx",
                            &Sig::Mono(synth::chime(f64::from(m + 12), 0.25)),
                            t + tn,
                            0.07,
                            pan,
                        );
                        if secs - tn < 1.5 * beat {
                            gap *= 1.35;
                        }
                        tn += gap;
                        i += 1;
                    }
                }
                "toy_bonk" => {
                    self.thump(mix, t, 0.26);
                    mix.place("fx", &Sig::Mono(synth::chime(79.0, 0.12)), t, 0.06, pan);
                }
                "toy_end" => self.tick(mix, t, 0.12),
                "toy_miss" => self.tick(mix, t, 0.1),
                // HELIUM: a breath, a bloop as the bubble leaves, a squeak up when it catches, and a pop
                "fx_bubble" => self.zip(mix, t, e.f(3).max(0.05), true, 0.1),
                "bubble" => {
                    mix.place("fx", &Sig::Mono(synth::pluck(72.0, 0.12)), t, 0.14, pan);
                }
                "float" => {
                    self.run(ctx, mix, &bus, t, &[mid, hi, TOP], 0.07, 0.24)?;
                    self.zip(mix, t, 0.3, true, 0.12);
                }
                "bubble_miss" => self.tick(mix, t, 0.1),
                "pop" => {
                    mix.place("fx", &Sig::Mono(synth::snare(0.06)), t, 0.3, pan);
                    self.thump(mix, t, 0.3);
                    self.play_note(ctx, mix, &bus, t, lo, 0.2, 0.26)?;
                }
                // ON REPEAT: a held note as the tape stops, its tune run backwards at speed, a thud where it ends
                "fx_repeat" => {
                    self.play_note(ctx, mix, &bus, t, hi, e.f(3), 0.2)?;
                    self.tick(mix, t, 0.14);
                }
                "repeat" => {
                    let secs = e.f(3).max(0.1);
                    self.run(ctx, mix, &bus, t, &[hi, mid, lo, mid, hi, mid, lo, lo], secs / 8.0, 0.2)?;
                    self.zip(mix, t, secs, false, 0.14);
                }
                "repeat_end" => {
                    self.thump(mix, t, 0.34);
                    mix.place("fx", &Sig::Mono(synth::snare(0.07)), t, 0.2, pan);
                    self.play_note(ctx, mix, &bus, t, hi, 0.25, 0.3)?;
                }
                "repeat_break" => self.tick(mix, t, 0.12),
                // the fast speck: a tripwire pings, a tally mark is a step up a scale, and the tally goes off
                "wire_hit" => {
                    mix.place("fx", &Sig::Mono(synth::chime(96.0, 0.08)), t, 0.06, pan);
                    self.tick(mix, t, 0.1);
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
                // WALTZING: oom pah pah for four bars (its own tune: the root, then the chord twice), a slam on
                // every one
                "waltz_go" => self.zip(mix, t, 0.25, true, 0.1),
                "waltz" => {
                    let (bar, bars) = (e.f(3), e.i(4));
                    for b in 0..bars {
                        let tb = t + bar * b as f64;
                        let tones = self.tones(ctx, ctx.q16(tb), HIGH)?;
                        let root = ctx
                            .harmony
                            .root_above(ctx.harmony.chord_at(ctx.q16(tb)), 46)
                            .map_err(bad)?;
                        mix.place("fx", &Sig::Mono(synth::bass(f64::from(root), bar / 3.0)), tb, 0.2, pan);
                        for third in 1..3 {
                            let tt = tb + bar * f64::from(third) / 3.0;
                            let m = tones[(b as usize + third as usize) % tones.len()];
                            self.play_note(ctx, mix, &bus, tt, m, bar / 4.0, 0.2)?;
                            mix.place("fx", &Sig::Mono(synth::pluck(f64::from(root + 12), 0.15)), tt, 0.1, pan);
                        }
                        // the tune: a held note that swings up a step each bar
                        self.play_note(ctx, mix, &bus, tb, tones[b as usize % tones.len()], bar * 0.6, 0.18)?;
                    }
                }
                "waltz_slam" => {
                    self.thump(mix, t, 0.34);
                    mix.place("fx", &Sig::Mono(synth::kick(0.9, 0.2, 150.0, 50.0)), t, 0.3, pan);
                    mix.place("fx", &Sig::Mono(synth::pluck(40.0, 0.35)), t, 0.2, pan);
                }
                "waltz_end" => {
                    self.run(ctx, mix, &bus, t, &[mid, hi], 0.08, 0.26)?;
                }
                "waltz_miss" => self.tick(mix, t, 0.1),
                // DAVID AND GOLIATH: the sling whirs faster and faster, a crack as it lets go, and the stone lands
                "sling" => {
                    let secs = e.f(4);
                    let mut tt = 0.0;
                    let mut gap = secs / 5.0;
                    while tt < secs - 0.02 {
                        let x = synth::whoosh(gap.clamp(0.06, 0.3), 600.0, 2600.0, true, seed + (tt * 100.0) as u64);
                        mix.place("fx", &Sig::Mono(x), t + tt, 0.09, pan);
                        tt += gap;
                        gap = (gap * 0.78).max(0.07);
                    }
                    self.play_note(ctx, mix, &bus, t, lo, secs * 0.9, 0.12)?;
                }
                "sling_lock" => {
                    mix.place("fx", &Sig::Mono(synth::chime(96.0, 0.12)), t, 0.08, pan);
                }
                "sling_shot" => {
                    mix.place("fx", &Sig::Mono(synth::snare(0.08)), t, 0.2, pan);
                    self.play_note(ctx, mix, &bus, t, hi, 0.12, 0.3)?;
                    self.zip(mix, t, 0.25, false, 0.16);
                }
                "sling_hit" => {
                    if e.i(5) == 1 {
                        mix.place("fx", &Sig::Mono(synth::kick(1.0, 0.35, 120.0, 38.0)), t, 0.5, pan);
                        mix.place("fx", &Sig::Mono(synth::thud(0.3, 200.0, 50.0, seed)), t, 0.36, pan);
                        mix.place("fx", &Sig::Mono(synth::crash(0.8)), t, 0.1, pan);
                        self.play_note(ctx, mix, &bus, t, hi, 0.5, 0.34)?;
                    } else {
                        mix.place("fx", &Sig::Mono(synth::pluck(50.0, 0.25)), t, 0.14, pan);
                    }
                }
                _ => {}
            }
        }
        // its small hits: a jab is a short high stab, a nip a pip
        let hits = ctx
            .rec
            .events
            .iter()
            .take_while(|e| e.t <= t_ko + 0.01)
            .filter(|e| e.kind == "hit" && e.who() == Some(k));
        for e in hits {
            let kind = e.s(7);
            if kind == "jab" || kind == "nip" || kind == "zip" || kind == "orbit" {
                let ms = self.tones(ctx, ctx.q16(e.t), HIGH)?;
                let n = (e.t / 0.13) as usize;
                let g = if kind == "nip" { 0.16 } else { 0.24 };
                self.play_note(ctx, mix, &bus, e.t, ms[n % ms.len()], 0.09, g)?;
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
