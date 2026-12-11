//! BASS TRUMPET's part while it is on the try-out workbench: the hammer throw (`bf_sim::brain::btrumpet`) as
//! music. Every bar the sword motif's three rising notes spin the blade up (TROMBONE's voice, borrowed: bass
//! trumpets are played by trombonists), each with a rattle of chain; the blade swishes once a turn, louder and
//! shorter as it speeds up; the throw is a rush of air with the chain running out, a rope it bounces off clanks,
//! the reel-in is a low stab and the chain whipping back; and each cut rings in its theme (a steel shing, a
//! thunderclap, a bronze gong, a hiss of hot metal). VALKYRIE RIDE: a horn call for each lane, hooves at the gallop
//! and a rush of air as its rider crosses, and a heavy blow where it tramples them. SHIELD CHARGE: a low note held
//! under the shields' whirr as it winds up, faster and louder; a clang where a shield bats them; the wall locking
//! with a clank and a high stab; a roar of air and a low blast as it charges; the biggest blow of all where it
//! meets them, ringing in its theme; a crash where a charge that missed meets the rope. SPLITTING THE ANVIL: a
//! whistle as the anvil falls and a heavy, ringing thud as it lands; the blow is the anvil's own high ring with a
//! crack and a low stab of the horn, the cracks crackle as they run, and each burst is a boom and a roar of fire
//! (the middle one biggest), ringing in its theme.

use bf_core::dmath;
use bf_core::harmony::HarmonyError;
use bf_core::py::{py_max, round_nd};
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError, Samples};
use bf_sound::synth;
use bf_sound::traits::{Bed, Played, Sound};

/// The name the part's errors carry.
const H: &str = "BASS TRUMPET";

/// The lowest root of the motif.
const LOW: i32 = 46;

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// BASS TRUMPET's part.
#[derive(Clone, Copy, Debug)]
pub struct BassTrumpetSound {
    k: usize,
}

impl BassTrumpetSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> BassTrumpetSound {
        BassTrumpetSound { k }
    }

    fn pan(&self) -> f64 {
        if self.k == 0 { -0.15 } else { 0.15 }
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

    /// The motif's notes at `t`: the chord's root from [`LOW`] up and the chord tones above it.
    fn motif(&self, ctx: &MusicCtx, t: f64) -> Result<Vec<i32>, MusicError> {
        let ch = ctx.harmony.chord_at(t);
        let r = ctx.harmony.root_above(ch, LOW).map_err(bad)?;
        let tones = ctx.harmony.chord_tones(r, r + 12, ch).map_err(bad)?;
        Ok(if tones.len() >= 3 {
            tones
        } else {
            vec![r, r + 4, r + 7, r + 12]
        })
    }

    /// A rattle of chain: `n` quick ticks over `secs`.
    fn rattle(&self, mix: &mut Mix, t: f64, secs: f64, n: usize, gain: f64) {
        for j in 0..n {
            let at = t + secs * j as f64 / n as f64;
            mix.place("fx", &Sig::Mono(synth::hat(0.025, false)), at, gain, self.pan());
        }
    }
}

impl Sound for BassTrumpetSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.4
    }

    fn send(&self) -> f64 {
        0.22
    }

    fn band(&self) -> (f64, f64) {
        (70.0, 1400.0)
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
        // the blade's swish, once a turn while it spins, from the spin pieces (`bt_spin`) to the next piece
        let pieces: Vec<_> = mine
            .iter()
            .filter(|e| matches!(e.kind.as_str(), "bt_spin" | "bt_throw" | "bt_bounce" | "bt_reel"))
            .collect();
        for (j, e) in pieces.iter().enumerate() {
            if e.kind != "bt_spin" {
                continue;
            }
            let end = pieces.get(j + 1).map_or(t_ko, |n| n.t).min(t_ko);
            let (w0, w1, secs) = (e.f(5), e.f(6), e.f(7).max(1e-6));
            let (mut a, mut t) = (0.0, e.t);
            let dt = 0.01;
            while t < end {
                let w = w0 + (w1 - w0) * ((t - e.t) / secs).clamp(0.0, 1.0);
                let a2 = a + w * dt;
                if (a2 / dmath::TAU).floor() > (a / dmath::TAU).floor() {
                    let turn = dmath::TAU / w.max(0.5);
                    let x = synth::whoosh(0.4 * turn, 500.0, 2600.0, true, seed_at(t));
                    mix.place("fx", &Sig::Mono(x), t, 0.02 + 0.006 * w, pan);
                }
                a = a2;
                t += dt;
            }
        }
        // SHIELD CHARGE's whirr: a swish each half turn of the shields, faster and louder as they wind up
        for (j, e) in mine.iter().enumerate() {
            if e.kind != "bs_wind" {
                continue;
            }
            let wind = e.f(4).max(1e-6);
            let lock = mine[j + 1..]
                .iter()
                .find(|n| n.kind == "bs_lock")
                .map_or(e.t + wind, |n| n.t);
            let end = (lock + 0.15).min(t_ko);
            let (mut a, mut t) = (0.0, e.t);
            let dt = 0.01;
            while t < end {
                let s = ((t - e.t) / wind).clamp(0.0, 1.0);
                let w = 3.0 + 15.0 * s * s;
                let a2 = a + w * dt;
                if (a2 / dmath::PI).floor() > (a / dmath::PI).floor() {
                    let half = dmath::PI / w;
                    let x = synth::whoosh(0.6 * half, 300.0, 1800.0 + 100.0 * w, true, seed_at(t));
                    mix.place("fx", &Sig::Mono(x), t, 0.025 + 0.007 * w, pan);
                }
                a = a2;
                t += dt;
            }
        }
        for e in mine {
            let t = e.t;
            let seed = seed_at(t);
            match e.kind.as_str() {
                // SHIELD CHARGE winds up: a low note held under the whirr
                "bs_wind" => {
                    let tq = ctx.q16(t);
                    let r = self.motif(ctx, tq)?[0] - 12;
                    let secs = e.f(4) + 0.2;
                    mix.place(&bus, &Sig::Mono(self.note(ctx, r, secs, 0.7)?), tq, 0.2, pan);
                }
                // a shield bats them away: a clang
                "bs_bat" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.12, 520.0, 200.0, seed)), t, 0.16, pan);
                    mix.place("fx", &Sig::Mono(synth::chime(74.0, 0.35)), t, 0.06, pan);
                    mix.place("fx", &Sig::Mono(synth::hat(0.1, true)), t, 0.05, pan);
                }
                // the wall locks: a clank and a high stab
                "bs_lock" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.1, 380.0, 140.0, seed)), t, 0.16, pan);
                    mix.place("fx", &Sig::Mono(synth::hat(0.06, false)), t, 0.07, pan);
                    let tq = ctx.q16(t);
                    let tones = self.motif(ctx, tq)?;
                    let m = tones[tones.len() - 1];
                    mix.place(&bus, &Sig::Mono(self.note(ctx, m, 0.3 * beat, 1.0)?), tq, 0.26, pan);
                }
                // the charge: a roar of air and a low blast
                "bs_go" => {
                    let x = synth::whoosh(0.6, 250.0, 3200.0, true, seed);
                    mix.place("fx", &Sig::Mono(x), t, 0.16, pan);
                    let tq = ctx.q16(t);
                    let r = self.motif(ctx, tq)?[0];
                    mix.place(&bus, &Sig::Mono(self.note(ctx, r, 0.7 * beat, 1.0)?), tq, 0.3, pan);
                }
                // it meets them: the biggest blow, ringing in its theme
                "bs_hit" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.5, 95.0, 30.0, seed)), t, 0.32, pan);
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::thud(0.14, 420.0, 160.0, seed + 1)),
                        t,
                        0.18,
                        pan,
                    );
                    mix.place("fx", &Sig::Mono(synth::hat(0.3, true)), t, 0.08, pan);
                    match e.i(7) {
                        1 => {
                            mix.place("fx", &Sig::Mono(synth::chime(79.0, 1.0)), t, 0.1, pan);
                            mix.place("fx", &Sig::Mono(synth::chime(86.0, 0.8)), t + 0.03, 0.07, pan);
                            mix.place("fx", &Sig::Mono(synth::chime(91.0, 0.6)), t + 0.06, 0.05, pan);
                        }
                        2 => {
                            mix.place(
                                "fx",
                                &Sig::Mono(synth::thud(0.9, 60.0, 24.0, seed + 2)),
                                t + 0.03,
                                0.24,
                                pan,
                            );
                            let x = synth::whoosh(0.7, 200.0, 900.0, false, seed);
                            mix.place("fx", &Sig::Mono(x), t, 0.09, pan);
                        }
                        3 => {
                            mix.place("fx", &Sig::Mono(synth::chime(50.0, 1.8)), t, 0.16, pan);
                            mix.place("fx", &Sig::Mono(synth::chime(57.0, 1.2)), t, 0.07, pan);
                        }
                        _ => {
                            let x = synth::whoosh(0.5, 3000.0, 9000.0, false, seed);
                            mix.place("fx", &Sig::Mono(x), t, 0.1, pan);
                        }
                    }
                }
                // SPLITTING THE ANVIL: the anvil falls with a whistle
                "ba_drop" => {
                    let secs = e.f(7).max(0.15);
                    let x = synth::whoosh(secs, 300.0, 2200.0, false, seed);
                    mix.place("fx", &Sig::Mono(x), t, 0.1, pan);
                }
                // it lands: a heavy thud and a low ring
                "ba_land" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.5, 85.0, 30.0, seed)), t, 0.3, pan);
                    mix.place(
                        "fx",
                        &Sig::Mono(synth::thud(0.12, 460.0, 180.0, seed + 1)),
                        t,
                        0.14,
                        pan,
                    );
                    mix.place("fx", &Sig::Mono(synth::chime(43.0, 1.2)), t, 0.08, pan);
                }
                // the blow: the anvil's high ring, a crack, a low stab, and the cracks crackling as they run
                "ba_split" => {
                    let theme = e.i(12);
                    let ring = match theme {
                        2 => [84.0, 91.0, 96.0],
                        3 => [88.0, 95.0, 100.0],
                        1 => [72.0, 79.0, 84.0],
                        _ => [76.0, 83.0, 88.0],
                    };
                    for (j, (m, secs)) in ring.into_iter().zip([1.6, 1.1, 0.7]).enumerate() {
                        let gain = [0.14, 0.08, 0.05][j];
                        mix.place("fx", &Sig::Mono(synth::chime(m, secs)), t + 0.01 * j as f64, gain, pan);
                    }
                    mix.place("fx", &Sig::Mono(synth::thud(0.18, 320.0, 110.0, seed)), t, 0.2, pan);
                    mix.place("fx", &Sig::Mono(synth::hat(0.2, true)), t, 0.08, pan);
                    let tq = ctx.q16(t);
                    let r = self.motif(ctx, tq)?[0] - 12;
                    mix.place(&bus, &Sig::Mono(self.note(ctx, r, 0.6 * beat, 1.0)?), tq, 0.26, pan);
                    let crack = e.f(11).max(0.1);
                    for j in 0..8 {
                        let at = t + 0.04 + crack * j as f64 / 8.0;
                        mix.place("fx", &Sig::Mono(synth::hat(0.02, false)), at, 0.06, pan);
                    }
                }
                // a burst: a boom and a roar of fire, the middle one biggest, ringing in its theme
                "ba_burst" => {
                    let main = e.i(5) == 0;
                    let g = if main { 1.0 } else { 0.55 };
                    let side = (e.f(3) / 3.0).clamp(-0.8, 0.8);
                    mix.place("fx", &Sig::Mono(synth::thud(0.7, 70.0, 24.0, seed)), t, 0.32 * g, side);
                    let x = synth::whoosh(0.6, 200.0, 1600.0, true, seed);
                    mix.place("fx", &Sig::Mono(x), t, 0.12 * g, side);
                    mix.place("fx", &Sig::Mono(synth::hat(0.3, true)), t, 0.07 * g, side);
                    match e.i(7) {
                        1 => {
                            let deep = synth::thud(0.9, 52.0, 20.0, seed + 2);
                            mix.place("fx", &Sig::Mono(deep), t + 0.02, 0.22 * g, side);
                        }
                        2 => {
                            mix.place("fx", &Sig::Mono(synth::chime(86.0, 1.0)), t, 0.08 * g, side);
                            mix.place("fx", &Sig::Mono(synth::chime(93.0, 0.7)), t + 0.03, 0.05 * g, side);
                        }
                        3 => {
                            mix.place("fx", &Sig::Mono(synth::chime(98.0, 0.6)), t, 0.07 * g, side);
                            mix.place("fx", &Sig::Mono(synth::chime(105.0, 0.5)), t + 0.02, 0.05 * g, side);
                            mix.place("fx", &Sig::Mono(synth::hat(0.25, true)), t + 0.03, 0.06 * g, side);
                        }
                        _ => {
                            let x = synth::whoosh(0.5, 3000.0, 9000.0, false, seed);
                            mix.place("fx", &Sig::Mono(x), t, 0.08 * g, side);
                        }
                    }
                }
                // a charge that missed meets the rope: a crash
                "bs_stop" if e.i(5) == 1 => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.22, 200.0, 70.0, seed)), t, 0.2, pan);
                    mix.place("fx", &Sig::Mono(synth::hat(0.18, true)), t, 0.06, pan);
                }
                // the sword motif: up the chord, one note a beat, the third held
                "bt_note" => {
                    let which = e.i(3).clamp(0, 2) as usize;
                    let tq = ctx.q16(t);
                    let tones = self.motif(ctx, tq)?;
                    let m = tones[which.min(tones.len() - 1)];
                    let (secs, vel) = [(0.8 * beat, 0.8), (0.8 * beat, 0.9), (1.5 * beat, 1.0)][which];
                    mix.place(&bus, &Sig::Mono(self.note(ctx, m, secs, vel)?), tq, 0.3, pan);
                    self.rattle(mix, t, 0.3 * beat, 3 + which, 0.05);
                }
                // the throw: a rush of air and the chain running out after the blade
                "bt_throw" => {
                    let x = synth::whoosh(0.45, 400.0, 3600.0, true, seed);
                    mix.place("fx", &Sig::Mono(x), t, 0.12, pan);
                    self.rattle(mix, t, 0.35, 9, 0.05);
                }
                // off a rope: a clank
                "bt_bounce" if e.i(7) == 1 => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.1, 700.0, 300.0, seed)), t, 0.14, pan);
                    mix.place("fx", &Sig::Mono(synth::hat(0.08, true)), t, 0.06, pan);
                }
                // the reel-in: a low stab, the chain whipping back
                "bt_reel" => {
                    let tq = ctx.q16(t);
                    let r = self.motif(ctx, tq)?[0] - 12;
                    mix.place(&bus, &Sig::Mono(self.note(ctx, r, 0.4 * beat, 0.9)?), tq, 0.22, pan);
                    let secs = e.f(5);
                    let x = synth::whoosh(secs.max(0.1), 700.0, 3200.0, false, seed);
                    mix.place("fx", &Sig::Mono(x), t, 0.07, pan);
                    self.rattle(mix, t, secs, 5, 0.045);
                }
                // VALKYRIE RIDE: each lane is a horn call (da-da-DAAH, a chord tone higher each lane), its rider a
                // gallop of hooves and a rush of air across the ring
                "bk_lane" => {
                    let i = e.i(3).clamp(0, 9) as usize;
                    let tq = ctx.q16(t);
                    let tones = self.motif(ctx, tq)?;
                    let n = tones.len();
                    let m = tones[i % n] + 12 * (i / n) as i32;
                    let call = [(0.0, m, 0.22, 0.85), (0.33, m, 0.14, 0.8), (0.5, m + 7, 0.6, 1.0)];
                    for (dt, mm, secs, vel) in call {
                        let x = self.note(ctx, mm, secs * beat * 2.0, vel)?;
                        mix.place(&bus, &Sig::Mono(x), tq + dt * beat, 0.26, pan);
                    }
                    let (go, secs) = (t + e.f(8), e.f(9).max(0.1));
                    let mid_x = 0.25 * (e.f(4) + e.f(6) - e.f(5) - e.f(7));
                    let side = (mid_x / 2.75).clamp(-0.8, 0.8);
                    let x = synth::whoosh(secs + 0.15, 300.0, 2400.0, true, seed);
                    mix.place("fx", &Sig::Mono(x), go - 0.05, 0.13, side);
                    let mut g = 0;
                    while 0.16 * f64::from(g) < secs + 0.05 {
                        for (j, (off, gain)) in [(0.0, 0.1), (0.045, 0.09), (0.1, 0.15)].into_iter().enumerate() {
                            let thud = synth::thud(0.07, 170.0, 60.0, seed + 7 * g as u64 + j as u64);
                            mix.place("fx", &Sig::Mono(thud), go + 0.16 * f64::from(g) + off, gain, side);
                        }
                        g += 1;
                    }
                }
                // a rider tramples them: a heavy blow, and the theme's ring
                "bk_hit" => {
                    mix.place("fx", &Sig::Mono(synth::thud(0.3, 120.0, 40.0, seed)), t, 0.22, pan);
                    mix.place("fx", &Sig::Mono(synth::hat(0.15, true)), t, 0.07, pan);
                    match e.i(8) {
                        1 => {
                            mix.place("fx", &Sig::Mono(synth::chime(84.0, 0.8)), t, 0.09, pan);
                            mix.place("fx", &Sig::Mono(synth::chime(91.0, 0.6)), t + 0.03, 0.05, pan);
                        }
                        2 => {
                            mix.place("fx", &Sig::Mono(synth::chime(96.0, 1.2)), t, 0.07, pan);
                            let x = synth::whoosh(0.5, 300.0, 1200.0, false, seed);
                            mix.place("fx", &Sig::Mono(x), t, 0.07, pan);
                        }
                        3 => {
                            mix.place("fx", &Sig::Mono(synth::thud(0.6, 70.0, 28.0, seed)), t, 0.22, pan);
                            mix.place("fx", &Sig::Mono(synth::hat(0.3, true)), t + 0.02, 0.08, pan);
                        }
                        _ => {
                            let x = synth::whoosh(0.4, 3000.0, 9000.0, false, seed);
                            mix.place("fx", &Sig::Mono(x), t, 0.08, pan);
                        }
                    }
                }
                // a cut, in its theme
                "bt_hit" => match e.i(6) {
                    1 => {
                        mix.place("fx", &Sig::Mono(synth::hat(0.18, true)), t, 0.12, pan);
                        mix.place(
                            "fx",
                            &Sig::Mono(synth::thud(0.35, 110.0, 36.0, seed)),
                            t + 0.02,
                            0.2,
                            pan,
                        );
                        let x = synth::whoosh(0.3, 2000.0, 7000.0, false, seed);
                        mix.place("fx", &Sig::Mono(x), t, 0.08, pan);
                    }
                    2 => {
                        mix.place("fx", &Sig::Mono(synth::chime(55.0, 1.4)), t, 0.14, pan);
                        mix.place("fx", &Sig::Mono(synth::chime(62.0, 1.0)), t, 0.06, pan);
                        mix.place("fx", &Sig::Mono(synth::thud(0.16, 220.0, 80.0, seed)), t, 0.16, pan);
                    }
                    3 => {
                        let x = synth::whoosh(0.4, 3000.0, 9000.0, false, seed);
                        mix.place("fx", &Sig::Mono(x), t, 0.09, pan);
                        mix.place("fx", &Sig::Mono(synth::thud(0.12, 320.0, 120.0, seed)), t, 0.16, pan);
                        mix.place("fx", &Sig::Mono(synth::hat(0.22, true)), t, 0.05, pan);
                    }
                    _ => {
                        let m = 94.0 + f64::from((seed % 5) as u32);
                        mix.place("fx", &Sig::Mono(synth::chime(m, 0.4)), t, 0.1, pan);
                        mix.place("fx", &Sig::Mono(synth::thud(0.07, 900.0, 400.0, seed)), t, 0.14, pan);
                        mix.place("fx", &Sig::Mono(synth::hat(0.09, true)), t, 0.06, pan);
                    }
                },
                _ => {}
            }
        }
        Ok(())
    }

    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let bus = self.bus(ctx);
        let t_hs = ctx.show.t_hs;
        let tones = self.motif(ctx, t_hs)?;
        for (j, &m) in tones.iter().rev().take(3).enumerate() {
            let x = self.note(ctx, m, 0.3, 0.8)?;
            mix.place(&bus, &Sig::Mono(x), t_hs + 0.14 * j as f64, 0.24, self.pan());
        }
        self.rattle(mix, t_hs, 0.5, 8, 0.05);
        Ok(())
    }
}
