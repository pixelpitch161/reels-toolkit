//! CONTRABASSOON's second form, heard: THE PLUMBER (`docs/studio/2026-12-23-contrabassoon-rework-design.md`), from the fight's
//! own events, on its own reed and on what a plumber makes besides ([`plumbing`]).
//!
//! The tune is *The Blue Danube* (Johann Strauss II, 1866), a question of five notes and an answer. LEFTY LOOSEY asks: a step,
//! CLANK, CREAK, CREAK, POP, 1 1 3 5 5. Every leak it leaves has one note of the answer and spits on it, *plip plip, plop
//! plop*: the tune starts full of holes and is whole when there are four. The fifth leak has a wrong note.
//!
//! FISHBOWL: three taps on the glass, each lower because the glass is fuller, then Schubert's *Trout* (1817), and whatever the
//! enemy plays is under water. THERE'S YOUR PROBLEM: the five notes downhill, one a bend, and the fifth does not come; then it
//! does, an octave lower than anything before. ROYAL FLUSH: the waltz in three at last, a lap a bar, and the GLUG is where the
//! last *plop* belongs.
//!
//! The band stops ([`Dip`]) for whatever nobody expects. The lowest note there is sounds only at the BANG, at the SPLASH and
//! when it has won.

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::py::{py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::player::loudest;
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::{Played, Sound};

use super::super::form2::{lost, won};
use super::{ContrabassoonSound, bad, plumbing};

/// The lowest note its tune starts on: 1 is the chord's root from here up.
const HOME: i32 = 38;
/// The lowest note it has.
const DEEP: i32 = 22;
/// How loud a note of its tune is on its bus over its loudest stretch of [`EAR`] seconds: 1 as a gain here.
const NOTE: f64 = 0.075;
const EAR: f64 = 0.15;
/// The most one of its own sounds may peak at on its bus.
const PEAK: f64 = 0.8;
/// The level of its metal, water and rubber against its own notes.
const FX: f64 = 1.15;

/// The questions, by the steps of the scale; a job asks the next one.
const ASKS: [[usize; 5]; 4] = [[1, 1, 3, 5, 5], [1, 1, 3, 5, 5], [1, 1, 3, 5, 8], [1, 1, 3, 5, 5]];
/// The answers: what a leak has, by its number, to the first two questions and to the third; the fifth leak's is half a step
/// over the fourth step.
const ANSWERS: [[usize; 4]; 2] = [[5, 3, 5, 3], [8, 5, 8, 5]];

/// The band gives way from `a` to `z`, down to `to`; `all`: the fighters and the effects too.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dip {
    a: f64,
    z: f64,
    to: f64,
    all: bool,
}

/// How long it takes the band to go and to come back (seconds).
const GO: f64 = 0.06;
const BACK: f64 = 0.03;

impl Dip {
    fn gain(&self, t: f64) -> f64 {
        let down = ((t - self.a) / GO).clamp(0.0, 1.0);
        let up = ((t - self.z) / BACK).clamp(0.0, 1.0);
        1.0 - (1.0 - self.to) * (down - up).max(0.0)
    }
}

/// A seed from an event's time.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// The notes of the scale on a chord from its root up: `at(1)` is home, `at(8)` its octave.
#[derive(Clone, Copy, Debug)]
struct Scale([i32; 8]);

impl Scale {
    fn at(&self, step: usize) -> i32 {
        self.0[step.clamp(1, 8) - 1]
    }
}

/// Where its sounds go.
struct Desk<'a, 'b> {
    ctx: &'a MusicCtx<'b>,
    mix: &'a mut Mix,
    bus: String,
    pp: String,
    pan: f64,
    beat: f64,
    /// Nothing new starts after this.
    end: f64,
}

impl Desk<'_, '_> {
    fn scale(&self, t: f64) -> Result<Scale, MusicError> {
        let h = &self.ctx.harmony;
        let ch = h.chord_at(t.max(0.0));
        let r = h.root_above(ch, HOME).map_err(bad)?;
        let mut s = [r, r + 2, r + 4, r + 5, r + 7, r + 9, r + 11, r + 12];
        let up = h.scale_notes(r, r + 11, Some(ch)).map_err(bad)?;
        if up.len() == 7 {
            s[..7].copy_from_slice(&up);
        }
        Ok(Scale(s))
    }

    /// The tone of the chord at `t` nearest to `m`: the tune goes on when the chord changes under it.
    fn near(&self, t: f64, m: i32) -> Result<i32, MusicError> {
        let h = &self.ctx.harmony;
        let tones = h.chord_tones(m - 4, m + 4, h.chord_at(t.max(0.0))).map_err(bad)?;
        Ok(tones.into_iter().min_by_key(|x| (x - m).abs()).unwrap_or(m))
    }

    /// The lowest root there is at `t`.
    fn deepest(&self, t: f64) -> Result<i32, MusicError> {
        let h = &self.ctx.harmony;
        h.root_above(h.chord_at(t.max(0.0)), DEEP).map_err(bad)
    }

    /// Its own reed on `m`, held for `dur` seconds.
    fn reed(&self, m: i32, dur: f64, vel: f64) -> Result<Vec<f64>, MusicError> {
        let dur = round_nd(dur.clamp(0.05, 4.0), 2);
        Ok(self
            .ctx
            .note(&self.pp, f64::from(m), dur, round_nd(dur + 0.3, 2), round_nd(vel, 1))?
            .to_vec())
    }

    /// `x` on its own bus at `t`, `gain` times as loud as a note of its tune.
    fn say(&mut self, x: Vec<f64>, t: f64, gain: f64) {
        let loud = loudest(&x, EAR);
        if t > self.end || loud < 1e-9 {
            return;
        }
        let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        let g = (gain * NOTE / loud).min(PEAK / peak);
        let bus = self.bus.clone();
        self.mix.place(&bus, &Sig::Mono(x), t, g, self.pan);
    }

    /// `x` on the shared effects at `t`, `gain` loud.
    fn fx(&mut self, x: Vec<f64>, t: f64, gain: f64) {
        self.fx_at(x, t, gain, self.pan);
    }

    fn fx_at(&mut self, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        if t <= self.end {
            self.mix.place("fx", &Sig::Mono(x), t, FX * gain, pan);
        }
    }

    /// A long effect, stopped at `end` or when the fight is.
    fn fx_until(&mut self, x: Vec<f64>, t: f64, gain: f64, end: f64) {
        let x = plumbing::upto(x, end.min(self.end) - t, 0.05);
        if !x.is_empty() {
            self.fx(x, t, gain);
        }
    }

    /// A note of its tune, dry and short; with `low` the octave under it carries it (and this one is for the small speakers).
    fn note(&mut self, m: i32, t: f64, dur: f64, gain: f64, low: bool) -> Played {
        let x = self.reed(m, dur, 1.0)?;
        if low && m - 12 >= DEEP {
            self.say(self.reed(m - 12, dur, 1.0)?, t, gain);
            self.say(x, t, 0.55 * gain);
        } else {
            self.say(x, t, gain);
        }
        Ok(())
    }

    /// The same, slid into from `from` half steps off.
    fn slide(&mut self, m: i32, from: f64, t: f64, dur: f64, gain: f64, low: bool) -> Played {
        let over = 0.45 * dur;
        let bend = |at: f64| 100.0 * from * (1.0 - (at / over).min(1.0));
        let x = plumbing::glide(&self.reed(m, dur, 1.0)?, bend);
        if low && m - 12 >= DEEP {
            let deep = plumbing::glide(&self.reed(m - 12, dur, 1.0)?, bend);
            self.say(deep, t, gain);
            self.say(x, t, 0.55 * gain);
        } else {
            self.say(x, t, gain);
        }
        Ok(())
    }

    /// A drop on the note `m`: a plink, and two octaves under it a very small parp.
    fn drip(&mut self, m: i32, t: f64, gain: f64, pan: f64) -> Played {
        self.fx_at(plumbing::plink(f64::from(m), 1.0), t, 0.6 * gain, pan);
        self.say(self.reed(m - 24, 0.07, 0.8)?, t, 0.7 * gain);
        Ok(())
    }

    /// The lowest note there is. A small speaker has nothing down there: so there is its octaves' reed too, and its rattle, which
    /// is what one hears of it on a telephone.
    fn rude(&mut self, t: f64, dur: f64, gain: f64) -> Played {
        let m = self.deepest(t)?;
        let tired = |at: f64| -120.0 * (at / dur - 0.6).max(0.0);
        for (up, g) in [(0, 1.0), (12, 0.9), (24, 0.5), (36, 0.3)] {
            let x = plumbing::glide(&self.reed(m + up, dur, 1.0)?, tired);
            self.say(x, t, gain * g);
        }
        let x = plumbing::rattle(synth::mtof(f64::from(m)), dur, seed_at(t));
        self.say(x, t, 0.8 * gain);
        Ok(())
    }

    /// Everything gives way through `dips`.
    fn hush(&mut self, dips: &[Dip]) {
        let names: Vec<String> = self.mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        for name in names {
            let own = name == self.bus || name == "fx";
            let b = self.mix.gives_way(&name);
            for d in dips.iter().filter(|d| d.all || !own) {
                let i0 = (d.a.max(0.0) * SRF) as usize;
                let i1 = ((((d.z + BACK) * SRF).max(0.0)) as usize).min(b.len());
                for (i, s) in b.iter_mut().enumerate().take(i1).skip(i0) {
                    let g = d.gain(i as f64 / SRF);
                    s[0] *= g;
                    s[1] *= g;
                }
            }
        }
    }
}

/// How a place in the ring sounds from the front: left to right.
fn pan_of(x: f64, z: f64) -> f64 {
    ((x - z) / 7.0).clamp(-0.6, 0.6)
}

/// The job it is at.
struct Job {
    n: usize,
    asks: [usize; 5],
    scale: Scale,
    low: bool,
}

/// The first event after `from` of one of `kinds`.
fn next<'a>(of: &[&'a Event], from: usize, kinds: &[&str]) -> Option<&'a Event> {
    of[from + 1..]
        .iter()
        .copied()
        .find(|e| kinds.contains(&e.kind.as_str()))
}

impl ContrabassoonSound {
    /// Whether it fights in this form.
    pub(super) fn plumber(&self, ctx: &MusicCtx) -> bool {
        ctx.rec
            .events
            .iter()
            .any(|e| e.kind == "cf_pose" && e.who() == Some(self.k))
    }

    fn desk<'a, 'b>(&self, ctx: &'a MusicCtx<'b>, mix: &'a mut Mix) -> Desk<'a, 'b> {
        Desk {
            ctx,
            mix,
            bus: self.bus(ctx),
            pp: ctx.cfg[self.k].pp.clone(),
            pan: if self.k == 0 { -0.12 } else { 0.12 },
            beat: ctx.show.grid.beat,
            end: ctx.show.t_ko + 0.01,
        }
    }

    /// What it did up to the K.O.
    fn mine<'a>(&self, ctx: &'a MusicCtx) -> Vec<&'a Event> {
        let own = |e: &&Event| {
            e.who() == Some(self.k)
                && ["cf_", "cfa_", "cfb_", "cfc_"].iter().any(|p| e.kind.starts_with(p))
                && e.kind != "cf_pose"
        };
        let t = ctx.show.t_ko + 0.01;
        ctx.rec.events.iter().take_while(|e| e.t <= t).filter(own).collect()
    }

    /// Its name on the card: the wrench, a note, and a drop too late.
    pub(super) fn named(&self, ctx: &MusicCtx, mix: &mut Mix, t: f64) -> Played {
        // (a frame late: a pop on the video's first sample is a step in its loop)
        let t = t + 0.03;
        let mut d = self.desk(ctx, mix);
        let s = d.scale(t)?;
        d.fx(plumbing::clang(900.0, 0.5, 5), t, 0.5);
        d.note(s.at(1), t, 0.3, 1.3, true)?;
        let m = s.at(5) + 24;
        let at = t + 0.62 * d.beat;
        d.drip(m, at, 1.0, 0.2)
    }

    /// The fight.
    pub(super) fn works(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mine = self.mine(ctx);
        let mut d = self.desk(ctx, mix);
        let beat = d.beat;
        let mut job = Job {
            n: 0,
            asks: ASKS[0],
            scale: d.scale(ctx.show.grid.t_fight)?,
            low: false,
        };
        let mut open = 0i32;
        let mut turns = 0;
        for (j, e) in mine.iter().enumerate() {
            let t = e.t;
            let seed = seed_at(t);
            let pan = |i: usize| pan_of(e.f(i), e.f(i + 1));
            match e.kind.as_str() {
                // ---- LEFTY LOOSEY
                "cf_job" => {
                    job = Job {
                        n: job.n + 1,
                        asks: ASKS[job.n % ASKS.len()],
                        scale: d.scale(t)?,
                        low: open >= 3,
                    };
                    turns = 0;
                    d.note(job.scale.at(job.asks[0]), t, 0.12, 0.75, job.low)?;
                }
                "cf_clank" => {
                    let on = e.i(3) == 1;
                    d.fx(plumbing::clang(900.0, if on { 0.42 } else { 0.26 }, seed), t, 0.6);
                    let m = d.near(t, job.scale.at(job.asks[1]))?;
                    d.note(m, t, if on { 0.2 } else { 0.1 }, if on { 1.1 } else { 0.6 }, job.low)?;
                }
                "cf_creak" => {
                    let up = e.i(4) < 0;
                    let step = job.asks[(2 + turns).min(3)];
                    turns += 1;
                    let m = d.near(t, job.scale.at(step))?;
                    d.slide(m, if up { -1.5 } else { 1.2 }, t, 0.62 * beat, 1.0, job.low)?;
                    let x = plumbing::creak(
                        0.74 * beat,
                        if up { 24.0 } else { 40.0 },
                        if up { 42.0 } else { 22.0 },
                        up,
                        seed,
                    );
                    d.fx(x, t, 0.5);
                }
                "cf_pop" => {
                    let m = d.near(t, job.scale.at(job.asks[4]))?;
                    let down = d.near(t, m - 12)?;
                    d.fx(plumbing::cork(400.0, seed), t, 0.8);
                    d.fx_at(plumbing::jet(1.3 * beat, 1900.0, 0.12, seed), t, 0.34, pan(4));
                    d.note(m, t, 0.55 * beat, 1.15, false)?;
                    d.note(down, t, 0.55 * beat, 1.0, true)?;
                }
                "cf_leak" => {
                    open += 1;
                    d.fx_at(plumbing::knock(64.0, 0.16, seed), t, 0.18, pan(4));
                }
                "cf_shut" => {
                    open -= 1;
                    if e.i(4) != 1 {
                        d.fx(plumbing::creak(0.12, 60.0, 50.0, true, seed), t, 0.12);
                    }
                }
                "cf_drip" => {
                    let answer = ANSWERS[usize::from(job.asks[4] == 8)];
                    let m = match usize::try_from(e.i(3)).ok().and_then(|i| answer.get(i)) {
                        Some(&step) => d.near(t, job.scale.at(step) + 24)?,
                        // (one drop too many: it is not even in the scale)
                        None => job.scale.at(1) + 30,
                    };
                    d.drip(m, t, 1.0, pan(5))?;
                    d.fx_at(plumbing::jet(0.16, 2900.0, 0.2, seed + e.i(3) as u64), t, 0.13, pan(5));
                    if e.i(9) == 1 {
                        d.fx_at(plumbing::splash(0.22, seed + 9), t + 0.03, 0.16, pan(7));
                    }
                }
                "cf_blast" => {
                    d.fx_at(plumbing::jet(0.6, 1700.0, 0.2, seed), t, 0.34, pan(4));
                    d.fx_at(plumbing::cork(300.0, seed), t, 0.4, pan(4));
                    if e.i(8) == 1 {
                        d.fx_at(plumbing::splash(0.5, seed + 9), t + 0.04, 0.32, pan(6));
                    }
                }
                // all gleams
                "cf_done" => {
                    let m = d.near(t, job.scale.at(5) + 24)?;
                    d.fx_at(plumbing::ting(f64::from(m), 0.5), t, 0.55, pan(3));
                }
                // and then it sees it
                "cf_oops" => d.fx_at(plumbing::squeak(seed + 3), t, 0.3, pan(3)),
                "cf_tap" => {
                    d.fx(plumbing::creak(0.2, 70.0, 48.0, true, seed), t, 0.24);
                    d.fx(plumbing::knock(57.0, 0.2, seed), t + 0.2, 0.3);
                }
                "cf_splat" => {
                    d.fx_at(synth::thud(0.3, 130.0, 42.0, seed), t, 0.42, pan(3));
                    d.fx_at(plumbing::splash(0.5, seed), t, 0.4, pan(3));
                    let m = d.near(t, job.scale.at(1) - 12)?;
                    d.note(m, t, 0.16, 0.9, false)?;
                }
                // PLUG IT: 1, 1 as it takes aim, 3 with the wrench, and the 5 does not get out
                "cf_line" => {
                    let m = d.near(t, job.scale.at(1))?;
                    d.note(m, t + 0.5 * beat, 0.12, 0.8, job.low)?;
                }
                "cf_clang" => match e.i(3) {
                    0 => d.fx(synth::whoosh(0.2, 300.0, 1800.0, false, seed), t, 0.22),
                    hit => {
                        d.fx_at(plumbing::clang(740.0, 0.7, seed), t, 0.62, pan(4));
                        d.fx_at(synth::thud(0.22, 170.0, 60.0, seed), t, 0.4, pan(4));
                        let m = d.near(t, job.scale.at(3))?;
                        d.note(m, t, 0.2, if hit == 1 { 1.2 } else { 0.9 }, job.low)?;
                    }
                },
                "cf_cork" => {
                    let bang = next(&mine, j, &["cf_pop", "cf_drop"]).map_or(t + 2.0 * beat, |n| n.t);
                    d.fx_at(plumbing::cork(210.0, seed), t, 0.5, pan(4));
                    let m = d.near(t, job.scale.at(5))?;
                    d.note(m, t, 0.05, 0.9, job.low)?;
                    let secs = (bang - t).clamp(0.2, 3.0);
                    d.fx_until(plumbing::gurgle(43.0, 60.0, secs, 11.0, seed), t + 0.1, 0.4, bang);
                    d.fx_until(plumbing::creak(secs, 12.0, 46.0, true, seed), t + 0.1, 0.2, bang);
                }
                // it goes up on its own water, and its note goes down
                "cf_ride" => {
                    let secs = (e.f(5) - t).clamp(0.3, 2.5);
                    let x = self::plumbing::glide(&d.reed(job.scale.at(1), secs, 1.0)?, |at| {
                        -1200.0 * (at / secs).min(1.0)
                    });
                    d.say(x, t, 1.0);
                }
                "cf_leap" => d.fx(synth::whoosh(0.24, 250.0, 1100.0, true, seed), t, 0.16),
                "cf_stomp" => {
                    d.fx_at(synth::thud(0.3, 120.0, 40.0, seed), t, 0.44, pan(3));
                    d.fx_at(plumbing::splash(0.4, seed), t, 0.26, pan(3));
                }
                "cf_poke" => d.fx_at(plumbing::knock(60.0, 0.12, seed), t, 0.22, pan(5)),
                "cf_drop" => d.fx_at(plumbing::clang(1150.0, 0.12, seed), t, 0.14, pan(3)),
                "cf_throw" => d.fx_at(synth::whoosh(0.3, 300.0, 1500.0, true, seed), t, 0.14, pan(3)),
                // a stone over a pond
                "cf_skip" => {
                    let n = e.i(6).clamp(1, 6) as i32;
                    let m = d.near(t, job.scale.at(1) + 24 + 3 * n)?;
                    d.fx_at(plumbing::plink(f64::from(m), 0.8), t, 0.4, pan(4));
                    d.fx_at(plumbing::splash(0.24, seed), t, 0.22, pan(4));
                }
                "cf_land" => d.fx_at(plumbing::splash(0.26, seed), t, 0.18, pan(3)),

                // ---- FISHBOWL
                "cfa_tap" => {
                    // (a tapped glass sounds lower the fuller it is)
                    let n = e.i(3).clamp(0, 2) as usize;
                    let s = d.scale(t)?;
                    let m = [s.at(3) + 24, s.at(1) + 24, s.at(5) + 12][n];
                    d.fx_at(plumbing::ting(f64::from(m), 0.35 * n as f64), t, 0.6, pan(4));
                    d.say(d.reed(m - 24, 0.1, 0.9)?, t, 0.8);
                    d.fx_at(
                        plumbing::gurgle(50.0 - 4.0 * n as f64, 60.0 - 4.0 * n as f64, 0.8 * beat, 13.0, seed),
                        t + 0.06,
                        0.3,
                        pan(4),
                    );
                }
                "cfa_fish" => {
                    d.fx_at(plumbing::splash(0.3, seed), t, 0.24, pan(3));
                    d.fx_at(plumbing::plink(65.0, 1.3), t, 0.4, pan(3));
                    self.trout(&mut d, &mine, j)?;
                }
                "cfa_tink" => {
                    let s = d.scale(t)?;
                    let m = s.at([5, 3][usize::from(e.i(3) % 2 == 1)]) + 24;
                    d.fx_at(plumbing::ting(f64::from(m), 0.9), t, 0.3, pan(5));
                }
                "cfa_wind" => {
                    let secs = (e.f(3) - t).clamp(0.1, 1.0);
                    d.fx_until(plumbing::creak(secs, 18.0, 44.0, true, seed), t, 0.16, e.f(3));
                }
                "cfa_clonk" => {
                    let hit = e.i(3) == 1;
                    let s = d.scale(t)?;
                    d.fx_at(plumbing::clang(900.0, 0.6, seed), t, 0.6, pan(4));
                    if hit {
                        d.fx_at(plumbing::ting(f64::from(s.at(3) + 24), 0.0), t, 0.55, pan(4));
                        d.fx_at(synth::thud(0.25, 190.0, 60.0, seed), t, 0.4, pan(4));
                        d.note(s.at(5), t, 0.4 * beat, 1.3, true)?;
                        // the water shoots out of the hole and runs out like the air out of a balloon
                        let out = next(&mine, j, &["cfa_out", "cfa_end"]).map_or(t + 2.0 * beat, |n| n.t);
                        let secs = (out - t).clamp(0.3, 3.0);
                        d.fx_until(plumbing::jet(secs, 2300.0, 0.1, seed), t + 0.02, 0.4, out);
                        let x = plumbing::glide(&d.reed(s.at(8), secs, 0.9)?, |at| {
                            -900.0 * at / secs + 60.0 * dmath::sin(40.0 * at)
                        });
                        d.say(x, t + 0.1, 0.5);
                    }
                }
                "cfa_bump" => {
                    let s = d.scale(t)?;
                    let m = s.at([5, 3, 1][(e.i(3).max(0) as usize) % 3]) + 24;
                    d.fx_at(plumbing::ting(f64::from(m), 0.2), t, 0.45, pan(4));
                    d.fx_at(synth::thud(0.18, 170.0, 70.0, seed), t, 0.3, pan(4));
                }
                "cfa_out" => d.fx_at(plumbing::plink(58.0, 1.2), t, 0.34, pan(3)),

                // ---- THERE'S YOUR PROBLEM
                "cfb_start" => {
                    // the pipe comes, bend by bend
                    for i in 0..6 {
                        let at = t + 0.12 * beat * f64::from(i);
                        d.fx_at(
                            plumbing::knock(46.0 + 3.0 * f64::from(i), 0.22, seed + i as u64),
                            at,
                            0.45,
                            0.3 - 0.12 * f64::from(i),
                        );
                    }
                }
                "cfb_swing" => {
                    let hit = e.i(3) == 1;
                    let s = d.scale(t)?;
                    d.fx_at(
                        plumbing::clang(800.0, 0.5, seed),
                        t,
                        if hit { 0.6 } else { 0.4 },
                        pan(4),
                    );
                    if hit {
                        d.fx_at(synth::thud(0.25, 180.0, 60.0, seed), t, 0.4, pan(4));
                        d.note(s.at(5), t, 0.3, 1.2, false)?;
                    }
                }
                "cfb_in" => {
                    let bang = e.f(4);
                    d.fx_until(plumbing::whirl((bang - t).clamp(0.3, 4.0), 5.0, seed), t, 0.1, bang);
                }
                "cfb_bend" => {
                    // downhill: 5, 3, 1
                    let s = d.scale(t)?;
                    let m = s.at([5, 3, 1][(e.i(3).max(0) as usize).min(2)]);
                    d.fx_at(plumbing::knock(f64::from(m), 0.5, seed), t, 0.62, pan(4));
                    d.fx_at(plumbing::clang(520.0, 0.3, seed), t, 0.2, pan(4));
                    d.note(m, t, 0.3, 1.2, false)?;
                }
                "cfb_stuck" => {
                    let bang = e.f(5);
                    let secs = (bang - t).clamp(0.3, 4.0);
                    // the pipe groans, harder and harder
                    d.fx_until(plumbing::creak(secs, 7.0, 40.0, true, seed), t + 0.1, 0.3, bang);
                }
                "cfb_duck" => {
                    d.fx_at(plumbing::cork(520.0, seed), t, 0.5, pan(3));
                    d.fx_at(plumbing::squeak(seed), t + 0.07, 0.4, pan(3));
                }
                "cfb_turn" => {
                    for i in 0..2 {
                        d.fx(
                            synth::thud(0.08, 160.0, 90.0, seed + i),
                            t + 0.24 * beat * i as f64,
                            0.14,
                        );
                    }
                }
                "cfb_bang" => {
                    d.fx_at(plumbing::cork(560.0, seed), t, 1.0, pan(3));
                    d.fx_at(plumbing::clang(330.0, 0.9, seed), t, 0.5, pan(3));
                    d.fx_at(synth::thud(0.7, 120.0, 34.0, seed), t, 0.7, pan(3));
                    d.rude(t, 0.95 * beat, 1.5)?;
                }
                "cfb_end" => {
                    for i in 0..5 {
                        d.fx(
                            plumbing::knock(61.0 - 4.0 * f64::from(i), 0.18, seed + i as u64),
                            t - 0.3 + 0.07 * f64::from(i),
                            0.16,
                        );
                    }
                }

                // ---- ROYAL FLUSH
                "cfc_start" => {
                    let pull = next(&mine, j, &["cfc_pull", "cfc_end"]).map_or(t + beat, |n| n.t);
                    d.fx_until(plumbing::chain(pull - t, seed), t, 0.4, pull);
                }
                "cfc_pull" => {
                    if e.i(3) == 0 {
                        // nothing happens
                        d.fx(plumbing::chain(0.16, seed), t, 0.26);
                        let m = d.near(t, job.scale.at(1))?;
                        let x = plumbing::glide(&d.reed(m, 0.24, 0.6)?, |at| -300.0 * at / 0.24);
                        d.say(x, t + 0.08, 0.6);
                    } else {
                        d.fx(plumbing::clang(610.0, 0.45, seed), t, 0.66);
                        d.fx(plumbing::clap(seed), t, 0.4);
                        d.fx(plumbing::chain(0.3, seed), t + 0.05, 0.3);
                    }
                }
                "cfc_seat" => {
                    d.fx(plumbing::clap(seed), t, 0.8);
                    d.fx(synth::thud(0.5, 100.0, 36.0, seed), t, 0.5);
                    let glug = next(&mine, j, &["cfc_glug", "cfc_end"]).map_or(t + 7.0 * beat, |n| n.t);
                    let secs = (glug - t).clamp(0.5, 8.0);
                    d.fx_until(plumbing::whirl(secs, 3.6, seed), t + 0.05, 0.42, glug + 0.1);
                    // the upbeat
                    let s = d.scale(t + beat)?;
                    d.note(s.at(1), t + 2.0 / 3.0 * beat, 0.14, 0.9, false)?;
                }
                "cfc_lap" => self.waltz(&mut d, t, e.i(3))?,
                "cfc_glug" => {
                    d.fx(plumbing::glug(seed), t, 0.95);
                    let m = d.scale(t)?.at(5);
                    let x = plumbing::glide(&d.reed(m, 0.5, 1.0)?, |at| -4200.0 * (at / 0.5).min(1.0) * at);
                    d.say(x, t, 1.0);
                }
                "cfc_splash" => {
                    d.fx(plumbing::splash(1.3, seed), t, 0.8);
                    d.fx(plumbing::jet(1.6 * beat, 1500.0, 0.08, seed), t, 0.5);
                    d.fx(synth::thud(0.8, 110.0, 32.0, seed), t, 0.7);
                    d.rude(t, 1.8 * beat, 1.6)?;
                }
                "cfc_duck" => {
                    d.fx(plumbing::quack(0.2), t, 1.1);
                    // the drop that was missing
                    let m = d.scale(t + beat)?.at(3) + 24;
                    if t + beat <= d.end {
                        d.fx(plumbing::plink(f64::from(m), 1.6), t + beat, 0.5);
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// *The Trout*, from its upbeat with the fish (event `j`) until the wrench is raised.
    fn trout(&self, d: &mut Desk, mine: &[&Event], j: usize) -> Played {
        let (t, beat) = (mine[j].t, d.beat);
        let stop = next(mine, j, &["cfa_wind", "cfa_clonk", "cfa_end"]).map_or(d.end, |e| e.t);
        for (at, step, long) in [
            (0.0, 5, 0.5),
            (1.0, 1, 0.6),
            (2.0, 1, 0.6),
            (3.0, 3, 0.6),
            (4.0, 3, 0.6),
            (5.0, 1, 1.4),
        ] {
            let at = t + at * beat;
            if at > stop - 0.1 {
                break;
            }
            let s = d.scale(at)?;
            let m = if step == 5 { s.at(5) - 12 } else { s.at(step) };
            d.note(m, at, (long * beat).min(stop - at), 1.0, false)?;
        }
        Ok(())
    }

    /// A lap in the bowl is a bar of the waltz, three notes in two beats: the question, then what is left of its answer.
    fn waltz(&self, d: &mut Desk, t: f64, lap: i64) -> Played {
        let third = 2.0 / 3.0 * d.beat;
        let s = d.scale(t)?;
        let low = d.near(t, s.at(1) - 12)?;
        d.note(low, t, 0.8 * third, 1.0, false)?;
        for i in [1.0, 2.0] {
            // pah, pah
            for step in [3, 5] {
                d.say(d.reed(s.at(step), 0.09, 0.7)?, t + i * third, 0.36);
            }
        }
        match lap {
            0 => {
                for (i, step) in [1, 3, 5].into_iter().enumerate() {
                    d.note(s.at(step), t + i as f64 * third, 0.75 * third, 1.15, false)?;
                }
            }
            1 => {
                d.note(s.at(5), t, 1.4 * third, 1.15, false)?;
                d.drip(s.at(5) + 24, t + 2.0 * third, 1.3, 0.2)?;
            }
            _ => {
                d.drip(s.at(5) + 24, t, 1.3, -0.2)?;
                d.drip(s.at(3) + 24, t + 2.0 * third, 1.3, 0.1)?;
            }
        }
        Ok(())
    }

    /// Where the band stops.
    fn dips(mine: &[&Event], beat: f64, t_ko: f64) -> Vec<Dip> {
        let mut out: Vec<Dip> = Vec::new();
        let mut add = |a: f64, z: f64, to: f64, all: bool| {
            let z = z.min(t_ko) - 0.004;
            if z > a + 0.05 {
                out.push(Dip { a, z, to, all });
            }
        };
        for (j, e) in mine.iter().enumerate() {
            let t = e.t;
            let until = |kinds: &[&str], or: f64| next(mine, j, kinds).map_or(or, |n| n.t);
            match e.kind.as_str() {
                // nothing comes. And nothing comes
                "cf_none" => add(t, until(&["cf_pop", "cf_drop", "cf_job"], t + beat), 0.3, false),
                "cf_cork" => add(t, until(&["cf_pop", "cf_drop"], t + 2.0 * beat), 0.42, false),
                "cfa_wind" => add(t, until(&["cfa_clonk", "cfa_end"], e.f(3)), 0.12, false),
                "cfb_stuck" => add(t + 0.1 * beat, until(&["cfb_bang", "cfb_end"], e.f(5)), 0.1, false),
                "cfc_start" => add(t, until(&["cfc_seat", "cfc_end"], t + 4.0 * beat), 0.12, false),
                "cfc_glug" => add(t + 0.75, until(&["cfc_splash", "cfc_end"], e.f(3)), 0.04, true),
                _ => {}
            }
        }
        out
    }

    /// The band's silences, and the enemy under water.
    pub(super) fn makes_way(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mine = self.mine(ctx);
        let enemy = ctx.bus_of(&ctx.show.names[self.enemy()]);
        let mut d = self.desk(ctx, mix);
        let mut under = Vec::new();
        for (j, e) in mine.iter().enumerate().filter(|(_, e)| e.kind == "cfa_fish") {
            let z = next(&mine, j, &["cfa_clonk", "cfa_out", "cfa_end"]).map_or(e.t + 8.0 * d.beat, |n| n.t);
            under.push((e.t, z.min(ctx.show.t_ko)));
        }
        if !under.is_empty() {
            let wet = |t: f64| {
                under
                    .iter()
                    .map(|&(a, z)| ((t - a) / 0.08).min((z - t) / 0.02).clamp(0.0, 1.0))
                    .fold(0.0, f64::max)
            };
            plumbing::drown(d.mix.bus_mut(&enemy), wet);
        }
        let dips = Self::dips(&mine, d.beat, ctx.show.t_ko);
        d.hush(&dips);
        Ok(())
    }

    /// It lost: a heap of pipes, its wrench, and one leak after the other stops.
    pub(super) fn beaten(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mine = self.mine(ctx);
        let hs = ctx.show.t_hs;
        let mut d = self.desk(ctx, mix);
        d.end = f64::MAX;
        for i in 0..7u64 {
            let at = hs + 0.05 + 0.09 * i as f64 + 0.04 * (i % 3) as f64;
            let pan = 0.5 * (i as f64 - 3.0) / 3.0;
            d.fx_at(plumbing::knock(66.0 - 3.0 * i as f64, 0.3, 90 + i), at, 0.3, pan);
        }
        let mut open: Vec<i64> = Vec::new();
        for e in &mine {
            match e.kind.as_str() {
                "cf_leak" => open.push(e.i(3)),
                "cf_shut" => open.retain(|&i| i != e.i(3)),
                _ => {}
            }
        }
        let l = lost(hs, ctx.show.grid.t_reassemble, open.len(), d.beat);
        d.fx(plumbing::clang(900.0, 0.8, 7), l.clang, 0.7);
        d.fx(plumbing::clang(980.0, 0.3, 8), l.clang + 0.22, 0.3);
        let s = d.scale(hs)?;
        for (n, _) in open.iter().enumerate() {
            // it drips on, and then somebody seems to have shut it
            let stop = l.stops + l.step * n as f64;
            let m = [s.at(5), s.at(3), s.at(5), s.at(3), s.at(1) + 6][n % 5] + 24;
            let mut at = hs + 0.3 + 0.11 * n as f64;
            while at < stop - 0.1 {
                d.fx(plumbing::plink(f64::from(m), 0.8), at, 0.2);
                at += d.beat;
            }
            d.fx(plumbing::creak(0.1, 70.0, 50.0, true, 11 + n as u64), stop - 0.1, 0.16);
            d.fx(plumbing::knock(60.0 - n as f64, 0.16, 31 + n as u64), stop, 0.3);
        }
        d.fx(plumbing::ting(f64::from(s.at(8) + 24), 0.0), l.fixed, 0.36);
        d.fx(plumbing::quack(0.2), l.quack, 0.8);
        Ok(())
    }

    /// It won: the question while it writes the bill; the last note is the chain.
    pub(super) fn proud(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let w = won(ctx.show.t_hs, ctx.show.grid.t_reassemble);
        let mut d = self.desk(ctx, mix);
        d.end = f64::MAX;
        let s = d.scale(w.sits)?;
        d.fx(plumbing::clap(3), w.sits, 0.6);
        for (i, t) in w.bill.into_iter().enumerate() {
            d.fx(plumbing::paper(0.13, 60 + i as u64), t - 0.13, 0.2);
            let m = d.near(t, s.at([1, 1, 3][i]))?;
            d.note(m, t, 0.22, 1.2, false)?;
        }
        let m = d.near(w.gleams, s.at(5))?;
        d.note(m, w.gleams, 0.3, 1.2, false)?;
        d.fx(plumbing::ting(f64::from(m + 24), 0.0), w.gleams, 0.36);
        d.fx(plumbing::chain((w.pulls - w.chain).max(0.1), 5), w.chain, 0.22);
        Ok(())
    }

    /// And what comes of that: with the band out of the way, whatever else plays.
    pub(super) fn flushed(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        if ctx.show.win != self.k || !ctx.show.t_ko.is_finite() {
            return Ok(());
        }
        let w = won(ctx.show.t_hs, ctx.show.grid.t_reassemble);
        let mut d = self.desk(ctx, mix);
        d.end = f64::MAX;
        d.hush(&[
            Dip {
                a: w.pulls - 0.03,
                z: w.gone,
                to: 0.4,
                all: true,
            },
            Dip {
                a: w.gone,
                z: w.splash - 0.004,
                to: 0.1,
                all: true,
            },
        ]);
        d.fx(plumbing::clang(610.0, 0.4, 9), w.pulls, 0.6);
        d.fx(plumbing::clap(4), w.pulls, 0.4);
        d.fx_until(plumbing::whirl((w.gone - w.glug).max(0.2), 2.6, 9), w.glug, 0.5, w.gone);
        d.fx(plumbing::glug(5), w.gone - 0.2, 0.9);
        d.fx(plumbing::squeak(6), w.gone + 0.6, 0.26);
        d.fx(
            plumbing::falls((w.splash - w.falls + 0.12).max(0.1)),
            w.falls - 0.12,
            0.12,
        );
        d.fx(plumbing::splash(1.0, 8), w.splash, 0.7);
        d.fx(synth::thud(0.6, 110.0, 34.0, 8), w.splash, 0.6);
        d.rude(w.splash, 1.3 * d.beat, 1.4)?;
        d.fx(plumbing::quack(0.2), w.quack, 1.0);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_core::event::Value;

    fn event(t: f64, kind: &str, fields: &[f64]) -> Event {
        let mut all = vec![Value::Int(0)];
        all.extend(fields.iter().map(|&v| Value::Float(v)));
        Event {
            t,
            kind: kind.into(),
            fields: all,
        }
    }

    /// The band is out of the way from the moment nothing comes until something does, and never longer than the fight.
    #[test]
    fn the_band_stops_for_what_nobody_expects() {
        let all = [
            event(10.0, "cf_none", &[0.0, 0.0]),
            event(10.8, "cf_pop", &[]),
            event(20.0, "cfc_glug", &[21.0, 1.0]),
        ];
        let mine: Vec<&Event> = all.iter().collect();
        let dips = ContrabassoonSound::dips(&mine, 0.42, 20.9);
        assert_eq!(dips.len(), 2);
        assert!((dips[0].a, dips[0].all) == (10.0, false) && (dips[0].z - 10.796).abs() < 1e-9);
        assert!(dips[1].all && (dips[1].z - 20.896).abs() < 1e-9, "{:?}", dips[1]);
        assert!((dips[0].gain(10.4) - 0.3).abs() < 1e-9);
        assert_eq!((dips[0].gain(9.9), dips[0].gain(10.9)), (1.0, 1.0));
    }
}
