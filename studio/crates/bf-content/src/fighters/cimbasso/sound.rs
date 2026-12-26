//! CIMBASSO's part: the note is the blow. HOUSE DOWN: a front snaps upright with a clack and a valve's click; the BRAAAM on
//! the chord's root blows it, it creaks as it goes, and it lands with a wooden slam (a deeper one, with splinters, on the
//! enemy; the shutters' clap when it is spared).
//!
//! MIND THE GLASS (`cg_*`): the stagehands' tiptoe is knocks of wood; the half-valve smear winds up as the cimbasso charges;
//! the pane breaks into a hundred small bells; the ropes creak out and let go with a twang; the second pane; small steps, and
//! *tink*.
//!
//! WRONG DOOR (`cd_*`): five valves click and five doors clack up, each on its own note up the chord; a knock, a slam, a
//! rattle with the light behind it, and out again; the last door creaks over and falls with the blast; the rest go
//! down the chord, clack, clack, clack, clack.
//!
//! FULL HOUSE (`ch_*`): a storey a beat, a stab up the chord on each; then nothing but one creak; the longest, lowest
//! BRAAAM there is under the fall; the slam of a whole theatre, the lump's scurrying, the burst, and the house claps. A
//! flower pot.

use std::collections::BTreeMap;

use bf_core::event::Event;
use bf_core::harmony::HarmonyError;
use bf_core::py::{py_max, round_nd};
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError, Samples};
use bf_sound::synth;
use bf_sound::traits::{Bed, Played, Sound};

use super::braaam::{braaam, smear};
use super::noises;

/// The name the part's errors carry.
const H: &str = "CIMBASSO";

/// The lowest root of a BRAAAM, and of a stab.
const LOW: i32 = 26;
const STAB: i32 = 38;

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// CIMBASSO's part.
#[derive(Clone, Copy, Debug)]
pub struct CimbassoSound {
    k: usize,
}

impl CimbassoSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> CimbassoSound {
        CimbassoSound { k }
    }

    fn pan(&self) -> f64 {
        if self.k == 0 { -0.15 } else { 0.15 }
    }

    /// A note of its voice held for `secs`.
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

    /// The chord's root at `t` from `low` up.
    fn root(ctx: &MusicCtx, t: f64, low: i32) -> Result<i32, MusicError> {
        ctx.harmony.root_above(ctx.harmony.chord_at(t), low).map_err(bad)
    }

    /// The chord's tones at `t` from the root over [`STAB`], up an octave and a half.
    fn tones(ctx: &MusicCtx, t: f64) -> Result<Vec<i32>, MusicError> {
        let ch = ctx.harmony.chord_at(t);
        let r = ctx.harmony.root_above(ch, STAB).map_err(bad)?;
        let tones = ctx.harmony.chord_tones(r, r + 20, ch).map_err(bad)?;
        Ok(if tones.len() >= 5 {
            tones
        } else {
            vec![r, r + 4, r + 7, r + 12, r + 16]
        })
    }
}

/// The blasts of a fight: a root and a length are the same samples wherever they come.
#[derive(Default)]
struct Blasts(BTreeMap<(i32, i64), Vec<f64>>);

impl Blasts {
    fn get(&mut self, m: i32, secs: f64) -> Vec<f64> {
        self.0
            .entry((m, (secs * 1000.0) as i64))
            .or_insert_with(|| braaam(f64::from(m), secs, 7 + m as u64))
            .clone()
    }
}

/// When the next of `mine` of one of `kinds` after `t` is, or `t + or`.
fn next(mine: &[&Event], t: f64, kinds: &[&str], or: f64) -> f64 {
    mine.iter()
        .find(|e| e.t > t && kinds.contains(&e.kind.as_str()))
        .map_or(t + or, |e| e.t.min(t + 3.0 * or))
}

impl Sound for CimbassoSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.3
    }

    fn send(&self) -> f64 {
        0.22
    }

    fn band(&self) -> (f64, f64) {
        (45.0, 1500.0)
    }

    #[allow(clippy::too_many_lines)]
    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let k = self.k;
        let (bus, pan) = (self.bus(ctx), self.pan());
        let (beat, t_ko) = (ctx.show.grid.beat, ctx.show.t_ko);
        let mine: Vec<&Event> = ctx
            .rec
            .events
            .iter()
            .take_while(|e| e.t <= t_ko + 0.01)
            .filter(|e| e.who() == Some(k))
            .collect();
        let mut blasts = Blasts::default();
        for e in &mine {
            let t = e.t;
            let seed = seed_at(t);
            let mut fx = |x: Vec<f64>, at: f64, g: f64, pan: f64| mix.place("fx", &Sig::Mono(x), at, g, pan);
            match e.kind.as_str() {
                // ---- HOUSE DOWN
                "cs_up" => {
                    fx(noises::valve(seed), t - 0.02, 0.06, pan);
                    fx(noises::clack(1.0 + 0.08 * e.i(3) as f64, seed), t + 0.12, 0.13, pan);
                }
                // the blow is the note
                "cs_blow" => {
                    let hang = e.i(5) != 0;
                    let slam = next(&mine, t, &["cs_slam"], beat);
                    fx(noises::creak((slam - t - 0.08).max(0.15), seed), t + 0.05, 0.07, pan);
                    let tq = ctx.q16(t);
                    let r = Self::root(ctx, tq, LOW)?;
                    let x = blasts.get(r, if hang { 0.7 * beat } else { 1.0 * beat });
                    mix.place(&bus, &Sig::Mono(x), tq, 0.42, pan);
                }
                // it hangs, and the second note takes it down
                "cs_toot" => {
                    let tq = ctx.q16(t);
                    let r = Self::root(ctx, tq, LOW)?;
                    mix.place(&bus, &Sig::Mono(blasts.get(r + 7, 0.5 * beat)), tq, 0.4, pan);
                }
                "cs_slam" => {
                    let hit = e.i(3) == 1;
                    fx(
                        noises::slam(if hit { 1.15 } else { 1.0 }, seed),
                        t,
                        if hit { 0.36 } else { 0.25 },
                        pan,
                    );
                    if hit {
                        fx(noises::clack(0.7, seed + 1), t + 0.05, 0.08, -pan);
                        fx(noises::clack(0.6, seed + 2), t + 0.13, 0.05, pan);
                    }
                }
                "cs_clap" => fx(noises::clack(0.75, seed), t, 0.17, pan),
                // the wrong way, over its own head: the note droops
                "cs_wrong" => {
                    let tq = ctx.q16(t);
                    let r = Self::root(ctx, tq, STAB)?;
                    let x = smear(f64::from(r + 5), f64::from(r - 4), 0.7 * beat, 5);
                    fx(noises::slam(0.9, seed), t + 0.8 * beat, 0.2, pan);
                    mix.place(&bus, &Sig::Mono(x), tq, 0.22, pan);
                }
                // ---- MIND THE GLASS
                "cg_start" => {
                    fx(noises::clack(1.0, seed), t + 0.1, 0.13, pan);
                    // on tiptoe, then they stand
                    for j in 0..7u64 {
                        let at = t + 0.25 * beat * (j as f64 + 1.0);
                        fx(
                            noises::clack(if j % 2 == 0 { 0.52 } else { 0.42 }, seed + j),
                            at,
                            0.06,
                            pan,
                        );
                    }
                    // two sly short notes for the first two steps
                    let tq = ctx.q16(t);
                    let tones = Self::tones(ctx, tq)?;
                    for (j, &m) in tones.iter().take(2).enumerate() {
                        let x = self.note(ctx, m, 0.2 * beat, 0.8)?;
                        mix.place(&bus, &Sig::Mono(x), tq + 0.25 * beat * j as f64, 0.24, pan);
                    }
                }
                "cg_dash" => {
                    let hit = next(&mine, t, &["cg_hit"], 0.6 * beat);
                    fx(synth::whoosh(0.35, 300.0, 2600.0, true, seed), t, 0.09, pan);
                    let tq = ctx.q16(t);
                    let r = Self::root(ctx, tq, STAB)?;
                    let x = smear(f64::from(r - 5), f64::from(r + 7), (hit - t).max(0.15), 3);
                    mix.place(&bus, &Sig::Mono(x), tq, 0.26, pan);
                }
                "cg_hit" => fx(synth::thud(0.2, 170.0, 62.0, seed), t, 0.16, -pan),
                "cg_crash" => {
                    let second = e.i(3) == 2;
                    fx(
                        noises::glass(if second { 1.25 } else { 1.0 }, seed),
                        t,
                        0.3,
                        if second { pan } else { -pan },
                    );
                    fx(synth::thud(0.3, 120.0, 44.0, seed), t, 0.16, -pan);
                    let tq = ctx.q16(t);
                    let r = Self::root(ctx, tq, LOW)?;
                    mix.place(&bus, &Sig::Mono(blasts.get(r, 0.6 * beat)), tq, 0.36, pan);
                }
                // the ropes stretch, and stretch
                "cg_rope" => {
                    fx(synth::thud(0.3, 110.0, 40.0, seed), t, 0.2, -pan);
                    let go = next(&mine, t, &["cg_twang"], 2.2 * beat);
                    fx(noises::creak((go - t).max(0.3), seed), t, 0.06, -pan);
                }
                "cg_twang" => fx(noises::twang(seed), t, 0.26, -pan),
                "cg_tink" => {
                    // small steps, a fall, and the little pane
                    for j in 0..4u64 {
                        let at = t - (0.9 - 0.13 * j as f64) * beat;
                        fx(noises::clack(0.36, seed + j), at, 0.03, pan);
                    }
                    fx(synth::thud(0.12, 190.0, 90.0, seed), t - 0.4 * beat, 0.08, pan);
                    fx(noises::tink(), t, 0.1, pan);
                }
                // ---- WRONG DOOR
                "cd_start" => {
                    let tq = ctx.q16(t);
                    let tones = Self::tones(ctx, tq)?;
                    for j in 0..5usize {
                        let at = 0.25 * beat * j as f64;
                        let side = 0.35 * (j as f64 - 2.0) / 2.0;
                        fx(noises::valve(seed + j as u64), t + at - 0.02, 0.06, side);
                        fx(
                            noises::clack(1.0 - 0.05 * j as f64, seed + j as u64),
                            t + at + 0.1,
                            0.13,
                            side,
                        );
                    }
                    for (j, &m) in tones.iter().take(5).enumerate() {
                        let x = self.note(ctx, m, 0.2 * beat, 0.9)?;
                        let at = tq + 0.25 * beat * j as f64;
                        mix.place(&bus, &Sig::Mono(x), at, 0.26, pan);
                    }
                }
                "cd_bat" => {
                    fx(synth::thud(0.18, 210.0, 80.0, seed), t, 0.18, pan);
                    fx(noises::clack(0.6, seed), t, 0.09, pan);
                    let tq = ctx.q16(t);
                    let tones = Self::tones(ctx, tq)?;
                    let m = tones[(e.i(3).clamp(0, 2) as usize + 1).min(tones.len() - 1)];
                    mix.place(&bus, &Sig::Mono(self.note(ctx, m, 0.25 * beat, 1.0)?), tq, 0.28, pan);
                }
                "cd_in" => fx(noises::door(seed), t, 0.3, -pan),
                // something behind it, and the pitch climbs
                "cd_lit" => {
                    let out = next(&mine, t, &["cd_out"], 0.5 * beat);
                    let secs = (out - t).max(0.1);
                    fx(noises::rattle(secs, seed), t, 0.1, pan);
                    let tq = ctx.q16(t);
                    let r = Self::root(ctx, tq, STAB)?;
                    let x = smear(f64::from(r), f64::from(r + 7 + 2 * e.i(3) as i32), secs, 9);
                    mix.place(&bus, &Sig::Mono(x), t, 0.2, pan);
                }
                "cd_out" => {
                    fx(noises::door(seed + 1), t, 0.2, pan);
                    fx(synth::whoosh(0.28, 500.0, 3600.0, true, seed), t, 0.12, pan);
                    // it swings to behind it
                    fx(noises::clack(1.1, seed), t + 0.8 * beat, 0.1, pan);
                }
                "cd_fall" => {
                    let slam = next(&mine, t, &["cd_slam"], 0.6 * beat);
                    fx(noises::creak((slam - t).max(0.15), seed), t, 0.11, pan);
                }
                "cd_slam" => {
                    fx(noises::slam(1.0, seed), t, 0.36, pan);
                    // the door in it flies open
                    fx(noises::clack(0.9, seed + 3), t + 0.1, 0.1, -pan);
                    let tq = ctx.q16(t);
                    let r = Self::root(ctx, tq, LOW)?;
                    mix.place(&bus, &Sig::Mono(blasts.get(r, 0.9 * beat)), tq, 0.42, pan);
                }
                "cd_clack" => {
                    fx(noises::clack(1.35, seed), t, 0.2, pan);
                    fx(synth::thud(0.16, 130.0, 58.0, seed), t, 0.1, pan);
                }
                // ---- FULL HOUSE
                "ch_storey" => {
                    let i = e.i(3).clamp(0, 3) as usize;
                    fx(noises::slam(0.8, seed), t + 0.13, 0.16, pan);
                    fx(noises::clack(1.4, seed), t + 0.13, 0.15, pan);
                    let tq = ctx.q16(t);
                    let tones = Self::tones(ctx, tq)?;
                    for (n, g) in [(0usize, 0.24), (i + 1, 0.28)] {
                        let x = self.note(ctx, tones[n.min(tones.len() - 1)], 0.45 * beat, 1.0)?;
                        mix.place(&bus, &Sig::Mono(x), tq, g, pan);
                    }
                }
                "ch_plant" => fx(synth::thud(0.25, 120.0, 46.0, seed), t, 0.18, pan),
                "ch_shove" => {
                    fx(synth::thud(0.2, 180.0, 70.0, seed), t, 0.2, pan);
                    let tq = ctx.q16(t);
                    let r = Self::root(ctx, tq, STAB)?;
                    mix.place(&bus, &Sig::Mono(self.note(ctx, r, 0.25 * beat, 1.0)?), tq, 0.26, pan);
                }
                // the longest note of all, under the whole fall
                "ch_blow" => {
                    let slam = next(&mine, t, &["ch_slam"], 2.0 * beat);
                    let secs = (slam - t).max(0.4);
                    fx(noises::creak(secs - 0.05, seed), t, 0.13, 0.0);
                    fx(synth::whoosh(secs, 90.0, 1400.0, true, seed), t, 0.12, 0.0);
                    let tq = ctx.q16(t);
                    let r = Self::root(ctx, tq, LOW)?;
                    mix.place(&bus, &Sig::Mono(blasts.get(r, secs)), tq, 0.5, 0.0);
                }
                "ch_slam" => {
                    fx(noises::slam(1.9, seed), t, 0.55, 0.0);
                    fx(synth::crash(1.4), t, 0.09, 0.0);
                    fx(noises::glass(1.4, seed), t + 0.03, 0.06, -pan);
                    // something runs about under the velvet
                    let out = next(&mine, t, &["ch_burst"], 1.5 * beat);
                    let mut at = t + 0.25;
                    let mut j = 0u64;
                    while at < out - 0.04 {
                        fx(
                            synth::thud(0.06, 150.0 + 30.0 * (j % 2) as f64, 85.0, seed + j),
                            at,
                            0.07,
                            -pan,
                        );
                        at += 0.075;
                        j += 1;
                    }
                }
                "ch_burst" => {
                    fx(noises::slam(0.7, seed), t, 0.26, -pan);
                    fx(synth::whoosh(0.3, 400.0, 3000.0, true, seed), t, 0.1, -pan);
                }
                "ch_drop" => {
                    for j in 0..12u64 {
                        fx(
                            noises::clack(1.0 + 0.3 * (j % 3) as f64, seed + j),
                            t + 0.05 * j as f64,
                            0.07,
                            0.0,
                        );
                    }
                    fx(noises::applause(1.5, seed), t + 0.1, 0.1, 0.0);
                }
                "ch_tink" => fx(noises::pot(seed), t, 0.13, pan),
                // broken off, any of them: a droop of the half-valve
                "cg_break" | "cd_break" | "ch_break" => {
                    let r = Self::root(ctx, t, STAB)?;
                    let x = smear(f64::from(r + 3), f64::from(r - 4), 0.3, 11);
                    mix.place(&bus, &Sig::Mono(x), t, 0.14, pan);
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let bus = self.bus(ctx);
        let t_hs = ctx.show.t_hs;
        // the last of its breath: a half-valve sigh to the bottom of the horn, and a board that falls late
        let r = Self::root(ctx, t_hs, STAB)?;
        let x = smear(f64::from(r + 7), f64::from(r - 9), 0.6, 13);
        mix.place(&bus, &Sig::Mono(x), t_hs, 0.3, self.pan());
        mix.place("fx", &Sig::Mono(noises::slam(0.7, 3)), t_hs + 0.62, 0.16, self.pan());
        Ok(())
    }
}
