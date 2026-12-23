//! CONTRABASS CLARINET's second form, heard: THE TUGBOAT (`docs/studio/2026-12-23-contrabass-clarinet-rework-design.md`), from the
//! fight's own events, on its own reed and on what a harbour in the fog makes besides ([`noises`]).
//!
//! The tune is the shanty *Drunken Sailor* (traditional, before 1839). A shove is one line of its verse, a bar long: the toots that
//! say where the tug will turn are its first notes, the motor runs in sixteenths under it, BOMP is "drunken" and TWANG is "sailor".
//! A shove that lands goes on to the next line; one that misses has to sing the same line again. "Up she rises" is never heard from
//! the tug: it belongs to the ship.
//!
//! Every special begins with the call a boat really gives when it has something in tow, one long and two short, and a rope that
//! creaks. OH BUOY: a bell, a cap, eight clicks, a glass note for every quarter, a ticking that doubles, BOOM. SHIP AHOY: a groan, two
//! *pings*, nothing at all while the eyes blink, slaps and slams, and one toot far too big. BIGGER BOAT: five toots, the answer (one
//! long, three short) an octave under the call, a hull that comes and comes, *tink*, "up she rises" at half speed, *boop*, CLANG,
//! *peep*.
//!
//! The band stops ([`Dip`]) for whatever nobody expects. Louder is never higher here: what is big is low.

use bf_core::event::{Event, Value};
use bf_core::py::{py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::player::loudest;
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::{Played, Sound};
use bf_sound::voice::engine2::play::{Play, Technique};

use super::{ContraSound, bad};

#[path = "sound_noises.rs"]
mod noises;
#[cfg(test)]
#[path = "sound_form2_tests.rs"]
mod tests;

/// The lowest note the verse calls 1: the chord's root from here up.
const HOME: i32 = 38;
/// The lowest note it has.
const DEEP: i32 = 26;
/// How loud a note of the verse is on its bus over its loudest stretch of [`EAR`] seconds: 1 as a gain here.
const NOTE: f64 = 0.1;
const EAR: f64 = 0.15;
/// The most one of its own sounds may peak at on its bus.
const PEAK: f64 = 0.8;
/// The level of the harbour's noises against its own notes.
const FX: f64 = 1.0;

/// A note of the verse: when in the bar and how long, in beats, and its step of the scale on the chord (1 is home, 8 its octave).
type Sung = (f64, f64, usize);

/// The verse, a line a bar. What shall we do with a drunken sailor; the same on the next chord; and once more, higher; early in the
/// morning. The steps are counted from the chord of the moment, as the tune itself does it (Dm, C, Dm, C and home).
const VERSE: [&[Sung]; 4] = [LINE, LINE, UPWARD, EARLY];
const LINE: &[Sung] = &[
    (0.0, 0.4, 5),
    (0.5, 0.2, 5),
    (0.75, 0.2, 5),
    (1.0, 0.4, 5),
    (1.5, 0.2, 5),
    (1.75, 0.2, 5),
    (2.0, 0.42, 5),
    (2.5, 0.42, 1),
    (3.0, 0.42, 3),
    (3.5, 0.42, 5),
];
const UPWARD: &[Sung] = &[
    (0.0, 0.4, 5),
    (0.5, 0.2, 5),
    (0.75, 0.2, 5),
    (1.0, 0.4, 5),
    (1.5, 0.2, 5),
    (1.75, 0.2, 5),
    (2.0, 0.42, 5),
    (2.5, 0.42, 6),
    (3.0, 0.42, 7),
    (3.5, 0.42, 8),
];
const EARLY: &[Sung] = &[
    (0.0, 0.42, 7),
    (0.5, 0.42, 5),
    (1.0, 0.42, 4),
    (1.5, 0.42, 2),
    (2.0, 0.8, 1),
    (3.0, 0.8, 1),
];

/// "Up she rises", a step a beat: the ship is in no hurry.
const RISES: [usize; 4] = [5, 1, 3, 5];

/// When the toots of a call come, in beats from its first; the picture's puffs over the funnel come then. Up to three they are the
/// rhythm of "What shall we", and five are what a ship gives that does not understand what the other one is doing.
pub(super) fn toots(n: i64) -> &'static [f64] {
    match n {
        ..=1 => &[0.0],
        2 => &[0.0, 0.5],
        3 => &[0.0, 0.5, 0.75],
        _ => &[0.0, 0.25, 0.5, 0.75, 1.0],
    }
}

/// The call before a special, over its two heaves: `(beat, beats long)`.
const TOWING: [(f64, f64); 3] = [(0.0, 0.86), (1.0, 0.3), (1.5, 0.3)];
/// The ship's answer, in beats from the start of BIGGER BOAT.
const ANSWER: [(f64, f64); 4] = [(3.0, 1.05), (4.5, 0.27), (5.0, 0.27), (5.5, 0.32)];
/// The kraken's eyes light up, and blink, in beats from the start of SHIP AHOY; the blink lasts [`BLINK`] seconds.
const EYES: [f64; 2] = [2.45, 2.6];
const SHUT: f64 = 3.0;
const BLINK: f64 = 0.25;
/// In BIGGER BOAT, in beats from its start: the tiny pull on the rope, the tyre on the hull, the chain, the last toot.
const PULL: f64 = 9.0;
const BOOP: f64 = 13.0;
const CHAIN: f64 = 13.5;
const PEEP: f64 = 15.0;

/// What ends whatever of a kind is going on.
const SPECIALS: [&str; 3] = ["kcm_start", "kcf_start", "kcs_start"];
const ENDS: [&str; 3] = ["kcm_end", "kcf_end", "kcs_end"];

/// When the end of a fight that the tug wins is heard: the ship's horn, how long, and the tug's own answer.
pub(super) fn won(tw: f64, beat: f64) -> (f64, f64, f64) {
    let secs = 4.0 * beat;
    (tw, secs, tw + secs + beat)
}

/// When a fight it loses is heard, from the end of the K.O.'s freeze, in seconds: the rope goes tight, the motor strains and gives
/// up, and three toots, each further off.
const LOST: [f64; 6] = [0.05, 0.45, 1.5, 2.2, 2.85, 3.6];

/// The band gives way from `a` to `z`, down to `to`; `all`: the fighters and the effects too.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dip {
    a: f64,
    z: f64,
    to: f64,
    all: bool,
}

/// How long it takes the band to go and to come back (seconds).
const GO: f64 = 0.05;
const BACK: f64 = 0.03;

impl Dip {
    fn gain(&self, t: f64) -> f64 {
        let down = ((t - self.a) / GO).clamp(0.0, 1.0);
        let up = ((t - self.z) / BACK).clamp(0.0, 1.0);
        1.0 - (1.0 - self.to) * (down - up).max(0.0)
    }
}

/// A seed from a time.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// The `i`th number of an event after who it is about, from 1; 0 if it has none.
fn num(e: &Event, i: usize) -> f64 {
    match e.fields.get(i) {
        Some(Value::Float(x)) if x.is_finite() => *x,
        Some(Value::Int(n)) => *n as f64,
        _ => 0.0,
    }
}

fn whole(e: &Event, i: usize) -> i64 {
    num(e, i).round() as i64
}

/// A time an event tells of: not before the event itself, and not in another bar altogether.
fn when(e: &Event, i: usize, or: f64) -> f64 {
    let t = num(e, i);
    if t > e.t - 0.05 && t < e.t + 12.0 { t } else { or }
}

/// How a place in the ring sounds from the front: left to right.
fn pan_of(e: &Event, i: usize) -> f64 {
    ((num(e, i) - num(e, i + 1)) / 7.0).clamp(-0.6, 0.6)
}

/// The first event after `from` of one of `kinds`.
fn next<'a>(of: &[&'a Event], from: usize, kinds: &[&str]) -> Option<&'a Event> {
    of[from + 1..]
        .iter()
        .copied()
        .find(|e| kinds.contains(&e.kind.as_str()))
}

/// The last event before `from` of one of `kinds`.
fn last<'a>(of: &[&'a Event], from: usize, kinds: &[&str]) -> Option<&'a Event> {
    of[..from]
        .iter()
        .rev()
        .copied()
        .find(|e| kinds.contains(&e.kind.as_str()))
}

/// The special that is going on at `of[at]`, if one is.
fn special<'a>(of: &[&'a Event], at: usize) -> Option<&'a Event> {
    last(
        of,
        at,
        &["kcm_start", "kcf_start", "kcs_start", "kcm_end", "kcf_end", "kcs_end"],
    )
    .filter(|e| SPECIALS.contains(&e.kind.as_str()))
}

/// When the special that begins at `of[at]` is over.
fn over(of: &[&Event], at: usize) -> f64 {
    next(of, at, &ENDS).map_or(f64::INFINITY, |e| e.t)
}

/// Whether the tug itself has tooted in the `secs` before `of[at]`.
fn called(of: &[&Event], at: usize, secs: f64) -> bool {
    last(of, at, &["kc_toot"]).is_some_and(|c| c.t > of[at].t - secs)
}

/// When the toot comes that is far too big for it: with its own toot if the fight has one for it, else half a beat before
/// somebody flies (`of[at]` is the fling).
fn too_big(of: &[&Event], at: usize, beat: f64) -> f64 {
    let fling = when(of[at], 5, of[at].t);
    match last(of, at, &["kc_toot", "kcf_slam", "kcf_grab", "kcf_start"]) {
        Some(c) if c.kind == "kc_toot" => when(c, 2, c.t),
        _ => fling - 0.5 * beat,
    }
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
        let mut s = [r, r + 2, r + 3, r + 5, r + 7, r + 9, r + 10, r + 12];
        let up = h.scale_notes(r, r + 11, Some(ch)).map_err(bad)?;
        if up.len() == 7 {
            s[..7].copy_from_slice(&up);
        }
        Ok(Scale(s))
    }

    /// The lowest root there is at `t`.
    fn deepest(&self, t: f64) -> Result<i32, MusicError> {
        let h = &self.ctx.harmony;
        h.root_above(h.chord_at(t.max(0.0)), DEEP).map_err(bad)
    }

    /// Its own reed on `m`, held for `dur` seconds, blown as `how`.
    fn reed(&self, m: i32, dur: f64, vel: f64, how: Technique) -> Result<Vec<f64>, MusicError> {
        let dur = round_nd(dur.clamp(0.05, 4.0), 2);
        let mut play = Play::plain(f64::from(m), dur, round_nd(vel, 1));
        play.technique = how;
        Ok(self.ctx.note_played(&self.pp, &play, round_nd(dur + 0.25, 2))?.to_vec())
    }

    /// `x` on its own bus at `t`, `gain` times as loud as a note of the verse.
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

    /// `x` on the shared effects at `t`, `gain` loud, heard at `pan`.
    fn fx(&mut self, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        if t <= self.end {
            self.mix.place("fx", &Sig::Mono(x), t, FX * gain, pan);
        }
    }

    /// The same for something long, stopped at `end` or when the fight is.
    fn fx_until(&mut self, x: Vec<f64>, t: f64, gain: f64, pan: f64, end: f64) {
        let x = noises::upto(x, end.min(self.end) - t, 0.04);
        if !x.is_empty() {
            self.fx(x, t, gain, pan);
        }
    }

    /// A note of the verse, on the reed and an octave under it.
    fn sing(&mut self, m: i32, t: f64, dur: f64, gain: f64, how: Technique) -> Played {
        let x = self.reed(m, dur, 1.0, how)?;
        self.say(x, t, gain);
        if m - 12 >= DEEP {
            let x = self.reed(m - 12, dur, 1.0, how)?;
            self.say(x, t, 0.6 * gain);
        }
        Ok(())
    }

    /// One toot on `m`: low, short and growly, with the flap over the pipe before it. A small speaker has the flap and the octaves.
    fn toot(&mut self, m: i32, t: f64, dur: f64, gain: f64) -> Played {
        for (up, g) in [(0, 1.0), (12, 0.8), (24, 0.5)] {
            let x = self.reed(m + up, dur, 1.0, Technique::Growl)?;
            self.say(x, t, gain * g);
        }
        let pan = self.pan;
        self.fx(noises::flap(seed_at(t)), t, 0.30 * gain, pan);
        Ok(())
    }

    /// The foghorn's grunt: the lowest note there is.
    fn grunt(&mut self, t: f64, dur: f64, gain: f64) -> Played {
        let m = self.deepest(t)?;
        for (up, g) in [(0, 1.0), (12, 0.9), (24, 0.6)] {
            let x = self.reed(m + up, dur, 1.0, Technique::Growl)?;
            self.say(x, t, gain * g);
        }
        Ok(())
    }

    /// The ship's horn on `m`, a fifth over it, blown for `secs`; the shorter the sooner it is gone.
    fn horn(&mut self, m: i32, t: f64, secs: f64, gain: f64, end: f64) {
        let tail = (0.35 * secs).clamp(0.08, 0.5);
        let mut x = noises::horn(f64::from(m), secs, tail, 71);
        noises::add(&mut x, &noises::horn(f64::from(m + 7), secs, tail, 72), 0.012, 0.55);
        self.fx_until(x, t, gain, 0.0, end);
    }

    /// The call of a boat with something in tow, and the rope that creaks under it.
    fn towing(&mut self, t: f64, end: f64) -> Played {
        let low = self.scale(t)?.at(5) - 12;
        for (b, long) in TOWING {
            let at = t + b * self.beat;
            if at < end {
                self.toot(low, at, long * self.beat, 1.7)?;
            }
        }
        self.heaves(t, end);
        Ok(())
    }

    /// HEAVE, HEAVE: twice, on the beat.
    fn heaves(&mut self, t: f64, end: f64) {
        for i in 0..2u32 {
            let at = t + f64::from(i) * self.beat;
            if at < end {
                let x = noises::creak(0.8 * self.beat, 22.0, 52.0 + 10.0 * f64::from(i), 60 + u64::from(i));
                self.fx_until(x, at, 0.6, 0.0, end);
            }
        }
    }

    /// Everything gives way through `dips`.
    fn hush(&mut self, dips: &[Dip]) {
        let names: Vec<String> = self.mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        for name in names {
            let own = name == self.bus || name == "fx";
            let b = self.mix.bus_mut(&name);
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

impl ContraSound {
    /// Whether it fights in this form.
    pub(super) fn tug(&self, ctx: &MusicCtx) -> bool {
        ctx.rec
            .events
            .iter()
            .any(|e| e.kind == "kc_pose" && e.who() == Some(self.k))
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
                && ["kc_", "kcm_", "kcf_", "kcs_"].iter().any(|p| e.kind.starts_with(p))
                && e.kind != "kc_pose"
        };
        let t = ctx.show.t_ko + 0.01;
        ctx.rec.events.iter().take_while(|e| e.t <= t).filter(own).collect()
    }

    /// Its name on the card: one toot, and something far bigger that answers from the fog.
    pub(super) fn named(&self, ctx: &MusicCtx, mix: &mut Mix, t: f64) -> Played {
        // (a frame late: a pop on the video's first sample is a step in its loop)
        let t = t + 0.03;
        let mut d = self.desk(ctx, mix);
        let low = d.scale(t)?.at(5) - 12;
        d.toot(low, t, 0.8 * d.beat, 1.5)?;
        let x = noises::far(&noises::horn(f64::from(low - 5), 1.4 * d.beat, 0.3, 71), 700.0);
        let at = t + 1.5 * d.beat;
        d.fx(x, at, 0.20, 0.0);
        Ok(())
    }

    /// The fight.
    pub(super) fn sails(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mine = self.mine(ctx);
        let mut d = self.desk(ctx, mix);
        let beat = d.beat;
        let mut landed = 0usize;
        let mut lit = 0i64;
        for (j, e) in mine.iter().enumerate() {
            let t = e.t;
            let seed = seed_at(t);
            let line = VERSE[landed % VERSE.len()];
            match e.kind.as_str() {
                // ---- TUG LIFE
                "kc_toot" => self.toots(&mut d, &mine, j, line)?,
                "kc_sail" => self.sail(&mut d, &mine, j, line)?,
                "kc_bomp" if whole(e, 5) == 1 => {
                    d.fx(noises::bomp(seed), t, 0.62, pan_of(e, 1));
                    // the motor has somebody before it now
                    let m = d.scale(t)?.at(5) - 12;
                    let stop = next(&mine, j, &["kc_twang", "kc_stop", "kc_spin"]).map_or(t + beat, |n| n.t);
                    let x = d.reed(m, (stop - t).clamp(0.1, 1.2 * beat), 1.0, Technique::Growl)?;
                    d.say(x, t, 0.8);
                }
                "kc_twang" => {
                    let hit = whole(e, 5) == 1;
                    let slack = if hit { 0.35 } else { 1.0 };
                    d.fx(
                        noises::twang(0.7, slack, seed),
                        t,
                        if hit { 0.66 } else { 0.62 },
                        pan_of(e, 1),
                    );
                    if hit {
                        landed += 1;
                    } else {
                        // yanked back: the motor swallows water
                        d.fx(noises::choke(0.8 * beat, seed), t + 0.25 * beat, 0.5, pan_of(e, 1));
                    }
                }
                "kc_loop" => {
                    // the rope lies round somebody's feet, and runs out
                    let snap = when(e, 2, t + beat);
                    let x = noises::creak((snap - t).clamp(0.1, 1.5), 16.0, 70.0, seed);
                    d.fx_until(x, t, 0.26, pan_of(e, 3), snap);
                }
                "kc_snap" => {
                    let hit = whole(e, 5) == 1;
                    // (its swish is before the crack)
                    let swish = 0.12;
                    d.fx(
                        noises::whip(swish, seed),
                        (t - swish).max(0.0),
                        if hit { 0.75 } else { 0.4 },
                        pan_of(e, 1),
                    );
                    d.fx(noises::twang(0.45, 0.2, seed), t, 0.4, pan_of(e, 1));
                    if hit {
                        landed += 1;
                    }
                }
                // a light more in the fog: as many strokes as there are lights now, two by two as a ship's bell is rung
                "kc_step" => {
                    let at = when(e, 2, t);
                    let m = f64::from(d.scale(at)?.at(5) + 36);
                    for i in 0..whole(e, 1).clamp(1, 6) {
                        let b = 0.25 * (i % 2) as f64 + 0.75 * (i / 2) as f64;
                        let x = noises::far(&noises::bell(m, 0.6), 3200.0);
                        d.fx(x, at + b * beat, 0.17, 0.0);
                    }
                }
                "kc_spin" => {
                    let secs = (when(e, 2, t + beat) - t).clamp(0.25, 1.2);
                    d.fx(noises::choke(secs, seed), t, 0.42, d.pan);
                }
                "kc_stop" => d.fx(noises::choke(0.2, seed), t, 0.6, d.pan),

                // ---- OH BUOY
                "kcm_start" => {
                    lit = whole(e, 3).clamp(0, 4);
                    d.towing(when(e, 1, t), over(&mine, j))?;
                }
                "kcm_glide" if whole(e, 7) == 0 => self.jolly(&mut d, &mine, j)?,
                "kcm_touch" => {
                    let first = last(&mine, j, &["kcm_start", "kcm_touch"]).is_some_and(|p| p.kind == "kcm_start");
                    let (by, pan) = (whole(e, 3), pan_of(e, 1));
                    d.fx(noises::tonk(seed), t, if by == 3 { 0.95 } else { 0.72 }, pan);
                    if first {
                        if by == 1 {
                            d.fx(noises::armed(seed), t + 0.02, 0.7, pan);
                        }
                        self.ticks(&mut d, &mine, j);
                    }
                    let now = whole(e, 4).clamp(lit, 4);
                    let s = d.scale(t)?;
                    for (i, q) in (lit..now).enumerate() {
                        // each a step of the chord over the one before
                        let m = s.at([1, 3, 5, 8][q as usize]) + 36;
                        d.fx(noises::ting(f64::from(m)), t + 0.05 + 0.25 * beat * i as f64, 0.66, pan);
                    }
                    lit = now;
                }
                "kcm_boom" => {
                    let pan = 0.5 * pan_of(e, 1);
                    let down = when(e, 4, t + 1.5 * beat);
                    if !called(&mine, j, 1.6 * beat) {
                        // the tug knows, and says so
                        let low = d.scale(t - beat)?.at(5) - 12;
                        for b in toots(3) {
                            d.toot(low, t + (b - 1.0) * beat, 0.17 * beat, 1.2)?;
                        }
                    }
                    d.fx(noises::boom(seed), t, 1.0, pan);
                    d.fx(
                        noises::water((down - t + 0.5).clamp(0.8, 2.2), seed),
                        t + 0.05,
                        0.42,
                        pan,
                    );
                    d.grunt(t, 0.6 * beat, 1.2)?;
                }

                // ---- SHIP AHOY
                "kcf_start" => {
                    let (t0, end) = (when(e, 1, t), over(&mine, j));
                    d.towing(t0, end)?;
                    // it pulls back
                    let at = t0 + 2.0 * beat;
                    let blink = t0 + SHUT * beat;
                    if at < end {
                        d.fx_until(noises::groan(0.98 * beat, seed), at, 0.62, 0.0, end.min(blink));
                        let m = f64::from(d.scale(at)?.at(5) + 24);
                        for (b, m) in EYES.into_iter().zip([m, m + 0.4]) {
                            d.fx_until(noises::ping(m), t0 + b * beat, 0.36, 0.0, end);
                        }
                    }
                }
                "kcf_slap" => {
                    let at = when(e, 5, t);
                    let hit = whole(e, 4) == 1;
                    d.fx(noises::slap(1.0, seed), at, if hit { 1.3 } else { 1.1 }, pan_of(e, 1));
                    let m = d.scale(at)?.at(5) - 12;
                    let x = d.reed(m, 0.25 * beat, 1.0, Technique::Slap)?;
                    d.say(x, at, 1.3);
                }
                "kcf_grab" => {
                    let pan = pan_of(e, 1);
                    d.fx(noises::slap(0.8, seed), t, 1.05, pan);
                    if whole(e, 3) == 1 {
                        let stop = next(&mine, j, &["kcf_slam", "kcf_fling", "kcf_end"]).map_or(t + beat, |n| n.t);
                        let x = noises::squeeze((stop - t).clamp(0.15, 1.2 * beat));
                        d.fx_until(x, t + 0.03, 1.2, pan, stop);
                    }
                }
                "kcf_slam" => {
                    let pan = pan_of(e, 1);
                    d.fx(noises::slap(1.5, seed), t, 1.05, pan);
                    d.fx(synth::thud(0.5, 150.0, 40.0, seed), t, 0.5, pan);
                    d.grunt(t, 0.35 * beat, 1.2)?;
                }
                "kcf_fling" => {
                    let (from, to) = (when(e, 5, t), when(e, 6, t + 0.75 * beat));
                    let at = too_big(&mine, j, beat);
                    d.blare(at, 1.3 * beat)?;
                    d.fx(
                        synth::whoosh((to - from).clamp(0.12, 1.0), 300.0, 2600.0, false, seed),
                        from,
                        0.5,
                        pan_of(e, 3),
                    );
                }

                // ---- BIGGER BOAT
                "kcs_start" => self.bigger(&mut d, &mine, j)?,
                "kcs_tink" => d.fx(noises::tink(), t, 0.5, 0.5 * pan_of(e, 1)),
                "kcs_push" => {
                    // a head that goes along the canvas
                    d.fx(noises::bomp(seed), t, 0.5, 0.5 * pan_of(e, 2));
                }
                "kcs_anchor" => {
                    let pan = pan_of(e, 1);
                    d.fx(
                        noises::clang(1.7, seed),
                        t,
                        if whole(e, 4) == 1 { 1.0 } else { 0.8 },
                        pan,
                    );
                    d.grunt(t, 0.8 * beat, 1.3)?;
                }
                _ => {}
            }
        }
        // the enemy is in the ropes, or in the post: the foghorn grunts
        let slams = ctx.rec.events.iter().take_while(|e| e.t <= ctx.show.t_ko + 0.01);
        for e in slams.filter(|e| e.kind == "hit" && e.who() == Some(self.k)) {
            if matches!(e.fields.get(5), Some(Value::Str(how)) if how == "rope_slam" || how == "wall") {
                d.grunt(e.t, 0.45 * beat, 1.15)?;
            }
        }
        Ok(())
    }

    /// Its toots, and the first notes of its line are what they play.
    fn toots(&self, d: &mut Desk, of: &[&Event], at: usize, line: &[Sung]) -> Played {
        let e = of[at];
        let (n, t) = (whole(e, 1), when(e, 2, e.t));
        let inside = special(of, at);
        if inside.is_some_and(|s| s.kind == "kcf_start") && next(of, at, &["kcf_fling", "kcf_end"]).is_some() {
            // (that one is far too big, and comes with the fling)
            return Ok(());
        }
        let s = d.scale(t)?;
        let (long, gain) = match n {
            ..=1 => (0.55, 1.25),
            2 => (0.36, 1.25),
            3 => (0.2, 1.25),
            _ => (0.17, 1.35),
        };
        let stop = next(of, at, &["kc_stop", "kc_spin"]).map_or(f64::INFINITY, |n| n.t);
        for &b in toots(n) {
            let step = if inside.is_some() || n > 3 {
                5
            } else {
                line.iter()
                    .rev()
                    .find(|(on, _, _)| *on <= b + 1e-9)
                    .map_or(5, |&(_, _, step)| step)
            };
            // (five are an alarm, and an octave over what will answer it)
            let down = if n > 3 { 0 } else { 12 };
            let when = t + b * d.beat;
            if when < stop {
                d.toot(s.at(step) - down, when, long * d.beat, gain)?;
            }
        }
        Ok(())
    }

    /// Full ahead: the motor in sixteenths, and the rest of the line over it.
    fn sail(&self, d: &mut Desk, of: &[&Event], at: usize, line: &[Sung]) -> Played {
        let e = of[at];
        let beat = d.beat;
        let t0 = when(e, 1, e.t);
        let bar = t0 - beat;
        // whatever stops it: the end of the rope, a hard hit, a special, the next call
        let stops = [
            "kc_stop",
            "kc_spin",
            "kc_toot",
            "kc_sail",
            SPECIALS[0],
            SPECIALS[1],
            SPECIALS[2],
        ];
        let stop = next(of, at, &stops).map_or(f64::INFINITY, |n| n.t);
        let taut = next(of, at, &["kc_twang", "kc_snap"]).map_or(f64::INFINITY, |n| n.t);
        let pushes = next(of, at, &["kc_bomp", "kc_twang", "kc_snap"])
            .filter(|n| n.kind == "kc_bomp" && whole(n, 5) == 1)
            .map_or(f64::INFINITY, |n| n.t);
        let motor = stop.min(taut).min(py_max(when(e, 2, t0 + 2.0 * beat), t0 + 2.0 * beat));
        let mut i = 0u32;
        loop {
            let t = t0 + 0.25 * f64::from(i) * beat;
            if t > motor - 0.03 {
                break;
            }
            let load = if t > pushes - 0.02 { 1.0 } else { 0.0 };
            let loud = if i.is_multiple_of(4) { 0.9 } else { 0.66 };
            let pan = d.pan;
            d.fx(
                noises::putt(load, 200 + u64::from(i)),
                t,
                loud * (1.0 + 0.2 * load),
                pan,
            );
            i += 1;
        }
        for &(b, long, step) in line.iter().filter(|(b, _, _)| *b >= 1.0) {
            let t = bar + b * beat;
            if t > stop - 0.03 {
                break;
            }
            let m = d.scale(t)?.at(step);
            // short and dry while it runs, growling once it pushes
            let how = if t > pushes - 0.02 && t < taut - 0.02 {
                Technique::Growl
            } else {
                Technique::BackTongue
            };
            d.sing(m, t, long * beat, if b.fract() == 0.0 { 1.7 } else { 1.35 }, how)?;
        }
        Ok(())
    }

    /// While it is a buoy it has a bell, and is in the best of moods.
    fn jolly(&self, d: &mut Desk, of: &[&Event], at: usize) -> Played {
        if last(of, at, &["kcm_start", "kcm_touch"]).is_none_or(|p| p.kind != "kcm_start") {
            return Ok(());
        }
        let e = of[at];
        let from = when(e, 5, e.t);
        let stop = next(of, at, &["kcm_touch", "kcm_boom", "kcm_end"]).map_or(when(e, 6, e.t + 2.0 * d.beat), |n| n.t);
        for i in 0..12 {
            let t = from + 0.5 * f64::from(i) * d.beat;
            if t > stop - 0.08 {
                break;
            }
            let s = d.scale(t)?;
            let m = s.at([8, 5, 8, 3][i as usize % 4]) + 24;
            d.fx(noises::bell(f64::from(m), 0.5), t, 0.85, 0.0);
        }
        Ok(())
    }

    /// The clock in the mine, from its first knock to the BOOM: twice as fast for the last two beats, and again for the last one.
    fn ticks(&self, d: &mut Desk, of: &[&Event], at: usize) {
        let Some(end) = next(of, at, &["kcm_boom", "kcm_end"]) else {
            return;
        };
        let mut left = end.t - of[at].t;
        let mut i = 0u32;
        // (backwards from the BOOM: that is where it has to come out)
        let mut t = end.t;
        while left > 0.0 && i < 200 {
            let far = (end.t - t) / d.beat;
            let step = if far < 0.99 {
                0.125
            } else if far < 1.99 {
                0.25
            } else {
                0.5
            } * d.beat;
            t -= step;
            left = t - of[at].t - 0.3;
            if left > 0.0 {
                let k = if i.is_multiple_of(2) { 0.86 } else { 0.72 };
                d.fx(noises::click(k, u64::from(i % 5)), t, 0.5, 0.0);
            }
            i += 1;
        }
    }

    /// BIGGER BOAT, all of it that has a time of its own. The five toots are the fight's own call.
    fn bigger(&self, d: &mut Desk, of: &[&Event], at: usize) -> Played {
        let e = of[at];
        let (t0, end, beat) = (when(e, 1, e.t), over(of, at), d.beat);
        let on = |b: f64| t0 + b * beat;
        let first = |kind: &str, or: f64| {
            next(of, at, &[kind, "kcs_end"])
                .filter(|n| n.kind == kind)
                .map_or(or, |n| n.t)
        };
        if !next(of, at, &["kc_toot", "kcs_tink"]).is_some_and(|n| n.kind == "kc_toot" && n.t < on(1.5))
            && !called(of, at, 0.5 * beat)
        {
            let m = d.scale(t0)?.at(5);
            for &b in toots(5) {
                d.toot(m, on(b), 0.17 * beat, 1.35)?;
            }
        }
        d.heaves(on(1.0), end);
        // the answer: the same note, an octave under the call
        for (b, long) in ANSWER {
            if on(b) < end {
                let m = Self::fit(d.scale(on(b))?.at(5), 28, 39);
                d.horn(m, on(b), long * beat, 1.0, end);
            }
        }
        let tink = first("kcs_tink", on(8.0));
        if tink < end {
            d.fx_until(
                noises::hull((tink - on(4.0)).clamp(0.5, 4.0), 5),
                on(4.0),
                0.75,
                0.0,
                tink.min(end),
            );
        }
        if on(PULL) < end {
            d.fx_until(noises::creak(0.16, 34.0, 60.0, 9), on(PULL), 0.32, 0.0, end);
        }
        // up she rises
        for (i, step) in RISES.into_iter().enumerate() {
            let t = on(PULL + i as f64);
            if t >= end {
                break;
            }
            let m = d.scale(t)?.at(step) - 12;
            // (the first one comes up out of nothing, after the creak)
            let late = if i == 0 { 0.4 * beat } else { 0.0 };
            let long = 0.74 * beat - late;
            d.horn(m, t + late, long, 0.62, end);
            d.sing(m + 12, t + late, long, 1.5, Technique::Growl)?;
        }
        let clang = first("kcs_anchor", on(14.0));
        if on(BOOP) < end {
            d.fx(noises::boop(), on(BOOP), 0.5, 0.0);
        }
        if on(CHAIN) < end {
            let x = noises::chain((clang - on(CHAIN)).clamp(0.15, 1.0), 5);
            d.fx_until(x, on(CHAIN), 0.5, 0.2, clang.min(end));
        }
        if on(PEEP) < end {
            d.peep(on(PEEP), 1.0)?;
        }
        Ok(())
    }

    /// Where the band stops.
    fn dips(of: &[&Event], beat: f64, t_ko: f64) -> Vec<Dip> {
        let mut out: Vec<Dip> = Vec::new();
        let mut add = |a: f64, z: f64, to: f64, all: bool, end: f64| {
            let z = z.min(t_ko).min(end) - 0.004;
            if z > a + 0.05 {
                out.push(Dip { a, z, to, all });
            }
        };
        for (j, e) in of.iter().enumerate() {
            let end = over(of, j);
            match e.kind.as_str() {
                // a merry bell, and after its first knock a clock
                "kcm_start" => {
                    let from = when(e, 1, e.t) + 2.0 * beat;
                    let first = next(of, j, &["kcm_touch", "kcm_boom", "kcm_end"]).map_or(from, |n| n.t);
                    add(from, first, 0.5, false, end);
                    let boom = next(of, j, &["kcm_boom", "kcm_end"]).map_or(first, |n| n.t);
                    add(first, boom - beat, 0.64, false, end);
                }
                "kcf_grab" => {
                    let z = next(of, j, &["kcf_slam", "kcf_fling", "kcf_end"]).map_or(e.t + beat, |n| n.t);
                    add(e.t, z, 0.5, false, f64::INFINITY);
                }
                // it ticks, the tug backs away, and BOOM
                "kcm_boom" => {
                    add(e.t - beat, e.t, 0.32, false, f64::INFINITY);
                    add(e.t, e.t + 0.8 * beat, 0.5, false, f64::INFINITY);
                }
                "kcf_start" => {
                    let t = when(e, 1, e.t);
                    add(t + 2.0 * beat, t + SHUT * beat, 0.42, false, end);
                    add(t + SHUT * beat - 0.02, t + SHUT * beat + BLINK, 0.0, true, end);
                }
                // two bored eyes, and then the toot
                "kcf_fling" => {
                    let horn = too_big(of, j, beat);
                    let from = last(of, j, &["kcf_slam", "kcf_grab"]).map_or(horn - beat, |s| s.t + 0.6 * beat);
                    add(from.max(horn - 1.6 * beat), horn, 0.22, false, f64::INFINITY);
                    add(horn, horn + 1.3 * beat, 0.42, false, f64::INFINITY);
                }
                "kcs_start" => {
                    let t = when(e, 1, e.t);
                    let on = |b: f64| t + b * beat;
                    let first = |kind: &str, or: f64| {
                        next(of, j, &[kind, "kcs_end"])
                            .filter(|n| n.kind == kind)
                            .map_or(or, |n| n.t)
                    };
                    let (tink, clang) = (first("kcs_tink", on(8.0)), first("kcs_anchor", on(14.0)));
                    // nobody answers. Then somebody does
                    add(on(2.0), on(3.0), 0.3, false, end);
                    add(on(3.0), on(5.9), 0.42, false, end);
                    add(on(6.4), tink - 0.02, 0.55, false, end);
                    add(tink - 0.02, on(PULL + 0.4), 0.0, false, end);
                    add(on(BOOP) - 0.05, clang, 0.05, false, end);
                    add(clang, clang + 0.7 * beat, 0.4, false, end);
                    add(on(PEEP) - 0.05, on(PEEP + 0.4), 0.3, false, end);
                }
                _ => {}
            }
        }
        out
    }

    /// The band's silences.
    pub(super) fn makes_way(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mine = self.mine(ctx);
        let mut d = self.desk(ctx, mix);
        let dips = Self::dips(&mine, d.beat, ctx.show.t_ko);
        d.hush(&dips);
        Ok(())
    }

    /// It lost: whoever is at the other end of the rope has had enough, and takes it along.
    pub(super) fn towed(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let hs = ctx.show.t_hs;
        let mut d = self.desk(ctx, mix);
        d.end = f64::MAX;
        let [rope, motor, gives_up, near, off, gone] = LOST.map(|x| hs + x);
        d.fx(noises::twang(0.5, 0.0, 3), rope, 0.5, 0.0);
        d.fx(noises::creak(motor - rope + 0.5, 14.0, 60.0, 8), rope + 0.05, 0.42, 0.0);
        // full astern, for all the good it does
        let mut t = motor;
        let mut i = 0u32;
        while t < gives_up {
            let pan = d.pan;
            d.fx(noises::putt(1.0, 300 + u64::from(i)), t, 0.42, pan);
            t += 0.082 - 0.030 * (t - motor) / (gives_up - motor);
            i += 1;
        }
        d.fx(noises::choke(0.55, 21), gives_up, 0.36, 0.0);
        let low = d.scale(hs)?.at(1) - 12;
        for (at, m, dull, gain) in [(near, 7, 1500.0, 0.52), (off, 3, 950.0, 0.38), (gone, 0, 620.0, 0.26)] {
            let mut x = d.reed(low + m, 0.26, 0.8, Technique::Normal)?;
            let up = d.reed(low + m + 12, 0.26, 0.8, Technique::Normal)?;
            noises::add(&mut x, &up, 0.0, 0.9);
            d.fx(noises::far(&x, dull), at, gain, 0.0);
        }
        Ok(())
    }

    /// It won, and the ship says so, over whatever else plays; the tug agrees.
    pub(super) fn answered(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        if ctx.show.win != self.k || !ctx.show.t_ko.is_finite() {
            return Ok(());
        }
        let mut d = self.desk(ctx, mix);
        d.end = f64::MAX;
        let (t, secs, toot) = won(ctx.q16(ctx.show.t_ko + 1.3), d.beat);
        let dip = |a: f64, z: f64, to: f64| Dip { a, z, to, all: false };
        d.hush(&[
            dip(t - 0.04, t + secs, 0.34),
            dip(toot - 0.04, toot + 0.7 * d.beat, 0.34),
        ]);
        let m = Self::fit(d.scale(t)?.at(1), 28, 39);
        d.horn(m, t, secs, 1.0, f64::INFINITY);
        d.peep(toot, 1.3)
    }
}

impl Desk<'_, '_> {
    /// The smallest toot it has.
    fn peep(&mut self, t: f64, gain: f64) -> Played {
        let m = self.scale(t)?.at(5) + 12;
        let x = self.reed(m, 0.16, 0.8, Technique::Normal)?;
        self.say(x, t, 0.9 * gain);
        let pan = self.pan;
        self.fx(noises::flap(9), t, 0.12 * gain, pan);
        Ok(())
    }

    /// The toot that is far too big for it, and what the kraken says to that.
    fn blare(&mut self, t: f64, secs: f64) -> Played {
        let m = self.deepest(t)?;
        self.grunt(t, secs, 1.5)?;
        self.fx(noises::horn(f64::from(m + 12), secs, 0.25, 77), t, 0.62, 0.0);
        // a squeal: blown, and hummed into, up and over
        let hum = synth::mtof(f64::from(m + 31)) * 1.5;
        let squeal = self.reed(m + 31, 0.42, 1.0, Technique::Flutter)?;
        let squeal = noises::glide(&squeal, |at| {
            700.0 * (at / 0.16).min(1.0) - 900.0 * ((at - 0.22) / 0.2).max(0.0)
        });
        let squeal: Vec<f64> = squeal
            .iter()
            .enumerate()
            .map(|(i, v)| v * (0.45 + 0.55 * bf_core::dmath::sin(bf_core::dmath::TAU * hum * i as f64 / SRF)))
            .collect();
        self.fx(noises::evened(squeal), t + 0.24, 0.75, 0.0);
        Ok(())
    }
}
