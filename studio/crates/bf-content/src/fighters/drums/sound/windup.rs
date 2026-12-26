//! DRUMS' second form (`bf_sim::brain::drumkit`, the wind-up drummer), heard. The groove IS the fight: its feet are the kick and the floor
//! tom, a step a beat; the stick in its tail plays the small drum on its head on the off-beats; the key in its back ticks, a hi-hat that goes twice as
//! fast with every gear; and it claps where it really claps. When the key is turned one hears that a beat ahead: krr-r-r-k.
//!
//! **There is a budget for crashes**: a clap is a snare, a kick and two plates that are stopped at once ([`CHOKE`]). Only one that has flattened the enemy on a
//! bar's first beat rings, once in two bars, and never just before a special's great stroke. A clap at thin air is a closed hi-hat.
//!
//! HEAD EMPTY shrinks the whole band to a tin box, with a toy kit and a music box in it, until the SNAP. HAT TRICK is one giant drum, tuned to the
//! chord, and before its last stroke nothing at all for two beats. ROUND OF APPLAUSE lets the music die; the crowd claps it awake; and the
//! biggest crash of the fight rings out.
//!
//! Everything in the fight is written down first and put into the mix last ([`Toy::perform`]): what sounds there already gives way to it, and the
//! silences are cut into all of it. Its written part (a kit's groove by the composer) is silent: this one follows the claps.

use std::collections::BTreeMap;

use bf_core::event::Event;
use bf_core::harmony::HarmonyError;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth::{self, FILTER_O};
use bf_sound::traits::{Played, Sound};

use super::super::when;
use super::toybox as toy;
use super::{DrumsSound, H};

/// How long the plates sound when they are stopped at once, when the enemy is flat between them, and when they may ring.
const CHOKE: f64 = 0.12;
const RINGS: f64 = 1.15;
/// Bars between two claps that ring; beats before a special, and before its great stroke, without one.
const RARE: f64 = 2.0;
const BEFORE: f64 = 2.0;

/// The buses a theme's own drummer plays on: he makes room, for there is one in the ring.
const DRUMMERS: [&str; 12] = [
    "drums", "drum", "kit", "perc", "u_perc", "p_drums", "hats", "kick", "break", "stomp", "cowbell", "taiko",
];
/// How loud he still is.
const ASIDE: f64 = 0.6;

/// How loud all of it goes on its own bus: under the Composed arrangement, where the level table (measured on its first form, which plays far less)
/// brings the bus up, and a fight's trim reaches 18 dB down from there and no further; and under Classic.
const LEVEL: [f64; 2] = [0.12, 0.85];
/// What a sound on the shared effects needs to be as loud as on its own bus, which the Composed arrangement levels against the band; and under
/// Classic, which does not.
const FX: [f64; 2] = [2.0, 1.1];

/// How long the clunk of the giant plates is heard when they stop.
const LATCH: f64 = 0.13;

/// How much louder than in the fight it plays when it has won: the others only accompany it.
const SOLO: f64 = 1.6;

/// The tail's last two taps in ROUND OF APPLAUSE, in beats from its start (the picture's too).
pub(crate) const LAST_TOKS: [f64; 2] = [2.5, 3.25];
/// Its foot shows the crowd where the beat is, in beats from the start.
pub(crate) const FOOT_TAPS: [f64; 3] = [7.5, 8.0, 8.5];
/// On its back it claps at the sky, in beats from its fall.
pub(crate) const SKY_CLAPS: [f64; 4] = [1.0, 1.5, 2.0, 2.5];

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// Where a spot of the ring sounds.
fn pan_of(x: f64, z: f64) -> f64 {
    ((x - z) * std::f64::consts::FRAC_1_SQRT_2 / 2.9).clamp(-1.0, 1.0) * 0.45
}

/// A seed from a time, so that two sounds of a kind are not the same samples.
fn seed(t: f64) -> u64 {
    (t.max(0.0) * 1000.0) as u64 % 9973
}

/// How loud something is over time: straight from point to point, and 1 before the first and after the last.
#[derive(Clone, Debug, PartialEq)]
struct Ride(Vec<(f64, f64)>);

impl Ride {
    fn gain(&self, t: f64) -> f64 {
        let p = &self.0;
        let i = p.partition_point(|q| q.0 <= t);
        if i == 0 || i == p.len() {
            return 1.0;
        }
        let (a, b) = (p[i - 1], p[i]);
        a.1 + (b.1 - a.1) * (t - a.0) / (b.0 - a.0).max(1e-9)
    }

    /// The same, but from `z` on it goes back to 1 within `back` seconds.
    fn cut(mut self, z: f64, back: f64) -> Ride {
        if self.0.last().is_some_and(|p| p.0 > z) {
            let g = self.gain(z);
            self.0.retain(|p| p.0 < z);
            if !self.0.is_empty() {
                self.0.push((z, g));
                self.0.push((z + back, 1.0));
            }
        }
        self
    }

    fn on(&self, bus: &mut [[f64; 2]]) {
        let (Some(a), Some(z)) = (self.0.first(), self.0.last()) else {
            return;
        };
        let at = |t: f64| ((t.max(0.0) * SRF) as usize).min(bus.len());
        let (i0, i1) = (at(a.0), at(z.0));
        for (i, s) in bus.iter_mut().enumerate().take(i1).skip(i0) {
            let g = self.gain(i as f64 / SRF);
            s[0] *= g;
            s[1] *= g;
        }
    }
}

/// Nobody makes a sound from `a` to `z`; what comes at `z` comes whole.
fn still(a: f64, z: f64) -> Ride {
    Ride(vec![(a - 0.012, 1.0), (a, 0.0), (z - 0.004, 0.0), (z - 0.0002, 1.0)])
}

/// The bus from `a` to `z` as a tin box plays it.
fn tin(bus: &mut [[f64; 2]], a: f64, z: f64) {
    let at = |t: f64| ((t.max(0.0) * SRF) as usize).min(bus.len());
    let (i0, i1) = (at(a), at(z));
    if i1 <= i0 + 100 {
        return;
    }
    let fade = 0.03 * SRF;
    for c in 0..2 {
        let x: Vec<f64> = bus[i0..i1].iter().map(|s| s[c]).collect();
        let small = synth::bp(&x, 520.0, 2900.0, FILTER_O);
        let n = i1 - i0;
        for (i, (s, v)) in bus[i0..i1].iter_mut().zip(small).enumerate() {
            let k = (i as f64 / fade).min((n - i) as f64 / (0.2 * fade)).clamp(0.0, 1.0);
            s[c] += (TIN * v - s[c]) * k;
        }
    }
}
/// How loud what is left of the band is in there.
const TIN: f64 = 0.7;

/// Every bus of `mix`, by name.
fn names(mix: &Mix) -> Vec<String> {
    mix.bus_names().iter().map(|s| (*s).to_string()).collect()
}

/// A sound written down.
struct Struck {
    bus: String,
    x: Vec<f64>,
    t: f64,
    g: f64,
    pan: f64,
}

/// A special of its, from its start to its end (or to where it was broken off, or the K.O.).
#[derive(Clone, Copy, Debug)]
struct Turn {
    a: f64,
    z: f64,
    broken: bool,
}

/// What it plays with, and what it has written down.
struct Toy<'a, 'c> {
    part: &'a DrumsSound,
    ctx: &'a MusicCtx<'c>,
    bus: String,
    beat: f64,
    s16: f64,
    /// FIGHT! and the K.O.
    t0: f64,
    t_ko: f64,
    pan: f64,
    /// How much louder it plays now: [`SOLO`] when it has won.
    up: f64,
    mine: Vec<&'c Event>,
    /// When it does something else than its groove.
    busy: Vec<(f64, f64)>,
    /// Its gears: from when, which.
    gears: Vec<(f64, usize)>,
    /// When its real claps are, and the great strokes no crash may ring before.
    claps: Vec<f64>,
    great: Vec<f64>,
    struck: Vec<Struck>,
    rides: Vec<Ride>,
    tins: Vec<(f64, f64)>,
    made: BTreeMap<(&'static str, i64), Vec<f64>>,
}

impl<'a, 'c> Toy<'a, 'c> {
    fn new(part: &'a DrumsSound, ctx: &'a MusicCtx<'c>) -> Toy<'a, 'c> {
        let grid = &ctx.show.grid;
        let t_ko = ctx.show.t_ko;
        let mine: Vec<&'c Event> = ctx
            .rec
            .events
            .iter()
            .take_while(|e| e.t <= t_ko + 0.01)
            .filter(|e| e.who() == Some(part.k) && e.kind.starts_with("dk"))
            .collect();
        let mut toy = Toy {
            part,
            ctx,
            bus: part.bus(ctx),
            beat: grid.beat,
            s16: grid.s16,
            t0: grid.t_fight,
            t_ko,
            pan: -0.12,
            up: 1.0,
            mine,
            busy: Vec::new(),
            gears: vec![(0.0, 0)],
            claps: Vec::new(),
            great: Vec::new(),
            struck: Vec::new(),
            rides: Vec::new(),
            tins: Vec::new(),
            made: BTreeMap::new(),
        };
        toy.read();
        toy
    }

    /// What the recording says about the whole fight.
    fn read(&mut self) {
        let mine = self.mine.clone();
        for e in &mine {
            match e.kind.as_str() {
                "dk_gear" => self.gears.push((e.f(4) - 0.02, (e.i(3).clamp(1, 4) - 1) as usize)),
                "dk_clap" => self.claps.push(self.on_beat(e.t)),
                "dka_snap" | "dkb_boom" | "dkc_crash" => self.great.push(self.on_beat(e.t)),
                "dk_topple" => self.busy.push((e.t, e.f(4))),
                "dk_slow" => self.busy.push((e.f(3) - 0.6 * self.beat, e.f(3) + 2.9 * self.beat)),
                "dka_start" | "dkb_start" | "dkc_start" => {
                    let w = self.turn(e);
                    self.busy.push((w.a, w.z));
                }
                _ => {}
            }
        }
        self.gears.sort_by(|a, b| a.0.total_cmp(&b.0));
    }

    /// The special that `e` starts.
    fn turn(&self, e: &Event) -> Turn {
        let end = format!("{}_end", &e.kind[..3]);
        let z = self
            .mine
            .iter()
            .find(|q| q.t > e.t + 1e-6 && (q.kind == end || q.kind == "dk_break"));
        Turn {
            a: self.on_beat(e.t),
            z: z.map_or(self.t_ko, |q| q.t),
            broken: z.is_some_and(|q| q.kind == "dk_break"),
        }
    }

    /// Where nobody makes a sound: from the end of HAT TRICK's roll to its last stroke; from when the giant plates stop to the crash.
    fn stills(&self) -> Vec<Ride> {
        let mut out = Vec::new();
        for e in &self.mine {
            let (from, stroke) = match e.kind.as_str() {
                "dkb_start" => ("dkb_roll", "dkb_boom"),
                "dkc_start" => ("dkc_lock", "dkc_crash"),
                _ => continue,
            };
            let w = self.turn(e);
            if let Some(q) = self.in_turn(w, from).first() {
                let a = if from == "dkb_roll" {
                    self.on_beat(q.f(4))
                } else {
                    self.on_beat(q.t) + LATCH
                };
                let z = self.in_turn(w, stroke).first().map_or(w.z, |q| self.on_beat(q.t));
                if z > a + 0.05 {
                    out.push(still(a, z));
                }
            }
        }
        out
    }

    /// The events of the kind `kind` in `w`.
    fn in_turn(&self, w: Turn, kind: &str) -> Vec<&'c Event> {
        self.mine
            .iter()
            .filter(|e| e.kind == kind && e.t >= w.a - 0.03 && e.t <= w.z + 0.03)
            .copied()
            .collect()
    }

    /// The sixteenth an event belongs to; its own time where there is none near (the fight's steps are not the music's).
    fn on_beat(&self, t: f64) -> f64 {
        let q = self.ctx.q16(t);
        if (q - t).abs() < 0.024 { q } else { t }
    }

    fn gear(&self, t: f64) -> usize {
        self.gears.iter().take_while(|g| g.0 <= t).last().map_or(0, |g| g.1)
    }

    fn is_busy(&self, t: f64) -> bool {
        self.busy.iter().any(|&(a, z)| a - 0.03 <= t && t < z - 0.03)
    }

    fn claps_at(&self, t: f64) -> bool {
        self.claps.iter().any(|c| (c - t).abs() < 0.03)
    }

    // ---- its notes

    /// The song's chord at `t` as notes of `lo` and up: the root, and the `i`th tone over it.
    fn chord(&self, t: f64, lo: i32, i: usize) -> Result<f64, MusicError> {
        let h = &self.ctx.harmony;
        let ch = h.chord_at(t.max(0.0));
        let r = h.root_above(ch, lo).map_err(bad)?;
        let up = h.chord_tones(r, r + 36, ch).map_err(bad)?;
        Ok(synth::mtof(f64::from(up.get(i).copied().unwrap_or(r))))
    }

    /// The fifth over the root (or what the chord has there), the lowest one from `lo` up.
    fn fifth(&self, t: f64, lo: i32) -> Result<f64, MusicError> {
        let h = &self.ctx.harmony;
        let pcs = h.chord_pcs(h.chord_at(t.max(0.0))).map_err(bad)?;
        let pc = pcs.get(2).or(pcs.last()).copied().unwrap_or(0);
        Ok(synth::mtof(f64::from(lo + (pc - lo).rem_euclid(12))))
    }

    /// `make`'s sound, made once for each `key`.
    fn once(&mut self, name: &'static str, key: f64, make: impl FnOnce() -> Vec<f64>) -> Vec<f64> {
        self.made
            .entry((name, (key * 100.0).round() as i64))
            .or_insert_with(make)
            .clone()
    }

    // ---- writing down

    fn put(&mut self, bus: &str, x: Vec<f64>, t: f64, g: f64, pan: f64) {
        // (what the numbers mean: 1 is as loud wherever it is played)
        let (of, up) = if bus == "fx" { (FX, 1.0) } else { (LEVEL, self.up) };
        let g = g * up * of[usize::from(!self.ctx.composed_on())];
        if g > 0.0 {
            self.struck.push(Struck {
                bus: bus.to_string(),
                x,
                t: t.max(0.0),
                g,
                pan,
            });
        }
    }

    /// `x` on its own bus, in the tone it has at `t` (hurt, muffled, out of tune: as any fighter's notes).
    fn own(&mut self, x: Vec<f64>, t: f64, g: f64, pan: f64) -> Played {
        let args = self.part.colour_args();
        let (y, k, _) = self.part.colour(self.ctx, &x, t, 0.4, &args)?;
        let bus = self.bus.clone();
        self.put(&bus, y, t, g * k, pan);
        Ok(())
    }

    /// `x` on its own bus, as it is: what is not its drums (the key, the toys, the crowd). A mix sets the band against everything that is not on a
    /// fighter's bus: what it plays on the shared effects would turn the band down for the whole fight.
    fn aside(&mut self, x: Vec<f64>, t: f64, g: f64, pan: f64) {
        let bus = self.bus.clone();
        self.put(&bus, x, t, g, pan);
    }

    /// `x` on the shared effects: only the great strokes, and what comes when the fight is over.
    fn fx(&mut self, x: Vec<f64>, t: f64, g: f64, pan: f64) {
        self.put("fx", x, t, g, pan);
    }

    /// A great stroke: as much of it on its own bus as a groove's, the rest on the shared effects (the mix turns down what stands out of a
    /// fighter's bus).
    fn great(&mut self, x: Vec<f64>, t: f64, g: f64, pan: f64) -> Played {
        self.own(x.clone(), t, 0.75 * g, pan)?;
        self.fx(x, t, 0.2 * g, pan);
        Ok(())
    }

    // ---- its kit

    /// The left foot: the kick, on the chord's root.
    fn foot(&mut self, t: f64, g: f64) -> Played {
        let f = self.chord(t, 33, 0)?;
        let x = self.once("kick", f, || toy::kick(f));
        self.own(x, t, 0.50 * g, 0.0)
    }

    /// The right foot: the floor tom, on the chord's fifth.
    fn floor_tom(&mut self, t: f64, g: f64) -> Played {
        let f = self.fifth(t, 41)?;
        let x = self.once("floor", f, || toy::skin(f, 0.17, 0.8, 301));
        self.own(x, t, 0.40 * g, 0.15)
    }

    /// Tom `i` of its kit, a chord tone, the higher the smaller; it rings for `ring` seconds.
    fn tom(&mut self, i: usize, t: f64, g: f64, ring: f64) -> Played {
        let f = self.chord(t, 45, i)?;
        let x = self.once(
            if ring > 0.15 { "tom" } else { "short tom" },
            f + 10_000.0 * (ring * 100.0).round(),
            || toy::skin(f, ring, 0.9, 311 + i as u64),
        );
        self.own(x, t, 0.42 * g, 0.12 * i as f64 - 0.2)
    }

    /// The stick in its tail, on the small drum on its head.
    fn tail(&mut self, t: f64, g: f64) -> Played {
        let which = i64::from(seed(t) % 2 == 1);
        let x = self.once("hat drum", which as f64, || toy::hat_drum(321 + which as u64));
        self.own(x, t, 0.30 * g, self.pan)
    }

    /// The key ticks.
    fn tick(&mut self, t: f64, g: f64) -> Played {
        let x = self.once("tick", 0.0, || {
            let mut x = toy::tsk();
            for (a, b) in x.iter_mut().zip(toy::click(1900.0)) {
                *a = 0.8 * *a + 0.5 * b;
            }
            x
        });
        self.own(x, t, 0.13 * g, 0.3)
    }

    /// Two plates together, a snare and a kick: a clap, `g` hard; stopped after [`CHOKE`], or let ring for `ring` seconds.
    fn clap(&mut self, t: f64, g: f64, ring: f64, pan: f64) -> Played {
        self.foot(t, 1.0 * g)?;
        let x = self.once("snare", 0.0, toy::snare);
        self.own(x, t, 0.42 * g, pan)?;
        let which = seed(t) % 3;
        let brass = if ring > CHOKE {
            self.once("ringing", ring, || toy::brass(ring, 410.0, 331))
        } else {
            self.once("brass", which as f64, || {
                toy::choke(toy::brass(0.8, 410.0 + 23.0 * which as f64, 332 + which), CHOKE, 0.05)
            })
        };
        self.own(brass, t, 0.50 * g, pan)
    }

    /// The key is turned, `n` clicks from `t` on, the last of them at `to`.
    fn key(&mut self, t: f64, to: f64, n: usize, f: f64, g: f64) {
        self.aside(toy::ratchet(n, (to - t).max(0.03), f, 1.35), t, g, self.pan);
    }

    /// A tok on wood, on the chord's tone `i`.
    fn tok(&mut self, i: usize, t: f64, g: f64, pan: f64) -> Played {
        let f = self.chord(t, 74, i)?;
        let x = self.once("tok", f, || toy::tok(f));
        self.own(x, t, 1.0 * g, pan)
    }

    // ---- its groove

    /// The feet, the tail and the key, beat by beat; the claps are the recording's.
    fn groove(&mut self) -> Played {
        let beats = ((self.t_ko - self.t0) / self.beat).ceil().max(0.0) as usize;
        for n in 0..beats {
            let t = self.t0 + n as f64 * self.beat;
            let (pos, gear) = (n % 4, self.gear(t));
            let g = [0.74, 0.84, 0.93, 1.0][gear];
            let s = self.s16;
            // a step a beat
            if !self.is_busy(t) && !self.claps_at(t) && t < self.t_ko - 0.02 {
                if pos % 2 == 0 {
                    self.foot(t, 0.92 * g)?;
                } else {
                    self.floor_tom(t, 0.95 * g)?;
                }
                if gear == 3 {
                    self.foot(t + 3.0 * s, 0.5)?;
                }
            }
            // the tail on the off-beat, and more of it the further it is wound
            let tail: &[(usize, f64)] = match (gear, pos) {
                (0, _) => &[(2, 0.75)],
                (1, 3) => &[(2, 0.85), (3, 0.5)],
                (1, _) => &[(2, 0.85)],
                (2, 1) => &[(1, 0.35), (2, 0.6), (3, 0.9)],
                (2, 3) => &[(1, 0.4), (2, 0.9), (3, 0.6)],
                (2, _) => &[(2, 0.9), (3, 0.35)],
                _ => &[(1, 0.5), (2, 1.0), (3, 0.65)],
            };
            for &(i, v) in tail {
                let at = t + i as f64 * s;
                if !self.is_busy(at) && !self.claps_at(at) && at < self.t_ko - 0.02 {
                    self.tail(at, v * g)?;
                }
            }
            // the key: a click a beat, two, four, and a blur
            let step = [4, 2, 1, 1][gear];
            for i in (0..4).step_by(step) {
                let at = t + i as f64 * s;
                if !self.is_busy(at) && at < self.t_ko - 0.02 {
                    self.tick(at, if i == 2 { 1.0 } else { 0.7 } * (0.8 + 0.2 * g))?;
                    if gear == 3 {
                        self.tick(at + 0.5 * s, 0.5)?;
                    }
                }
            }
            // wound to the end: the crowd claps along
            if gear == 3 && !self.is_busy(t) && t < self.t_ko - 0.02 {
                self.crowd(t, 0.10, 14)?;
            }
        }
        Ok(())
    }

    /// The crowd claps once, all round, `n` hands at a side.
    fn crowd(&mut self, t: f64, g: f64, n: usize) -> Played {
        let v = seed(t) % 2;
        for (i, pan) in [-0.6, 0.0, 0.6].into_iter().enumerate() {
            let key = (n as u64 * 10 + 2 * i as u64 + v) as f64;
            let x = self.once("crowd", key, || toy::crowd(n, 0.034, 341 + key as u64));
            self.aside(x, t, g, pan);
        }
        Ok(())
    }

    /// A clap at `t` may ring: on a bar's first beat, once in [`RARE`] bars, and not just before a great stroke.
    fn may_ring(&self, t: f64, last: f64) -> bool {
        let beats = (t - self.t0) / self.beat;
        (beats - 4.0 * (beats / 4.0).round()).abs() < 0.1
            && t - last > 4.0 * RARE * self.beat - 0.05
            && !self.great.iter().any(|&b| b > t && b - t < BEFORE * self.beat + 0.05)
            && !self.busy.iter().any(|&(a, _)| a > t && a - t < BEFORE * self.beat)
    }

    /// CLAP TRAP and what goes with it.
    #[allow(clippy::too_many_lines)]
    fn trap(&mut self) -> Played {
        let (beat, s) = (self.beat, self.s16);
        let mine = self.mine.clone();
        // (FIGHT! is a clap that rings)
        let mut rang = self.t0;
        let mut gear = 0usize;
        for (i, e) in mine.iter().enumerate() {
            let t = self.on_beat(e.t);
            let me = self.pan;
            match e.kind.as_str() {
                "dk_gear" => {
                    let (new, from) = ((e.i(3).clamp(1, 4) - 1) as usize, e.f(4));
                    if new > gear && from > t + 0.1 && !self.is_busy(t) && !self.is_busy(from) {
                        // the beat before the gear: krr-r-r-k, higher and longer the further it is wound
                        let f = self.chord(t, 79, new)?;
                        let x = toy::ratchet(4 + 2 * new, from - t, f, 1.35);
                        let g = 0.36 + 0.05 * new as f64;
                        self.own(x, t, 2.0 * g, me)?;
                    }
                    gear = new;
                }
                "dk_key" => {
                    // a blow winds it by a click, a clap by two
                    let up = (e.f(3).clamp(0.0, 12.0) / 2.0) as usize;
                    if e.i(4) == 0 && !self.is_busy(t) {
                        let f = self.chord(t, 84, up.min(5))?;
                        let x = self.once("one click", f, || toy::click(f));
                        self.aside(x, e.t + 0.02, 0.20, me);
                    }
                }
                "dk_arm" if e.i(8) == 0 => {
                    // tip, tap, krrk: the fill its feet stamp into the clap
                    let to = self.on_beat(e.f(4));
                    let from = to - 0.5 * beat;
                    let g = [0.7, 0.8, 0.9, 1.0][self.gear(to)];
                    self.tom(3, from, 0.72 * g, 0.12)?;
                    self.tom(1, from + s, 0.88 * g, 0.12)?;
                    self.key(from + s, to - 0.03, 3, 1500.0, 0.13);
                }
                "dk_clap" => {
                    let (out, pan) = (e.i(7), pan_of(e.f(4), e.f(5)));
                    let g = [0.88, 0.92, 0.96, 1.0][(e.i(8).clamp(1, 4) - 1) as usize];
                    let flat = out == 1 || out == 2;
                    if out == 0 {
                        // thin air: tsk
                        let x = self.once("tsk", 0.0, toy::tsk);
                        self.own(x, t, 0.46, pan)?;
                        self.foot(t, 0.45)?;
                        continue;
                    }
                    let ring = if flat && self.may_ring(t, rang) {
                        rang = t;
                        RINGS
                    } else {
                        CHOKE
                    };
                    self.clap(t, g, ring, pan)?;
                    let open = t + e.f(9);
                    match out {
                        1 => {
                            // a coin: it rolls off on its edge, and spins down
                            let until = mine[i..]
                                .iter()
                                .find(|q| q.kind == "dk_flat")
                                .map_or(open + 1.7 * beat, |q| q.f(5));
                            let long = (until - open).clamp(0.35, 1.4);
                            let f = self.chord(t, 88, 0)?;
                            self.aside(toy::coin(long, f, 351), open, 0.40, pan);
                        }
                        3 => {
                            // soap
                            self.aside(toy::squeak(0.24), t + 0.05, 0.42, pan);
                            self.aside(toy::pop(500.0, 1300.0, 0.05), t + 0.27, 0.34, pan);
                        }
                        4 => self.aside(toy::pop(300.0, 1100.0, 0.12), t + 0.04, 0.38, pan),
                        5 => {
                            // round again: a pop
                            let f = self.chord(t, 60, 0)?;
                            self.aside(toy::pop(f, 2.0 * f, 0.10), t + 0.07, 0.50, pan);
                        }
                        6 => self.aside(toy::brass(0.3, 760.0, 352), t, 0.24, pan),
                        _ => {}
                    }
                }
                "dk_shiver" => {
                    let long = (e.f(3) - e.t - 0.08).clamp(0.1, 0.6);
                    self.aside(toy::shiver(long, seed(t)), t + 0.10, 0.34, me);
                }
                "dk_stamp" => {
                    // ba-dum
                    let pan = pan_of(e.f(3), e.f(4));
                    if e.i(5) == 0 {
                        self.tom(1, t, 0.9, 0.14)?;
                    } else {
                        self.foot(t, 1.0)?;
                        self.floor_tom(t, 1.0)?;
                        self.aside(toy::rolling(0.35, 353), t + 0.05, 0.22, pan);
                    }
                    self.aside(toy::skin(190.0, 0.08, 1.0, 354), t, 0.24, pan);
                }
                "dk_tok" => {
                    let pan = pan_of(e.f(3), e.f(4));
                    self.tok(1, t, 0.62, pan)?;
                    self.tok(2, t + 0.25 * beat, 0.5, pan)?;
                }
                "dk_bat" => {
                    let pan = pan_of(e.f(3), e.f(4));
                    self.tail(t, 1.2)?;
                    self.tok(0, t, 0.75, pan)?;
                    self.aside(synth::whoosh(0.22, 700.0, 3800.0, true, 355), t + 0.01, 0.40, pan);
                }
                "dk_topple" => self.topples(t, e.f(4))?,
                "dk_up" => {
                    self.aside(toy::pop(260.0, 620.0, 0.09), t, 0.46, me);
                    self.key(t + 0.05, t + 0.05 + 0.5 * beat, 3, 700.0, 0.40);
                }
                "dk_hoop" => {
                    let (from, there, back) = (e.f(7), e.f(8), e.f(9));
                    let (a, b) = (pan_of(e.f(3), e.f(4)), pan_of(e.f(5), e.f(6)));
                    self.across(toy::rolling((there - from).clamp(0.1, 2.0), 356), from, 0.40, a, b);
                    self.aside(
                        toy::choke(toy::brass(0.3, 900.0, 357), 0.04, 0.05),
                        self.on_beat(there),
                        0.24,
                        b,
                    );
                    self.across(toy::rolling((back - there).clamp(0.1, 2.0), 358), there, 0.32, b, a);
                    let x = self.once("tsk", 0.0, toy::tsk);
                    self.own(x, self.on_beat(back), 0.3, a)?;
                    self.foot(self.on_beat(from), 0.8)?;
                }
                "dk_hooped" => {
                    let pan = pan_of(e.f(3), e.f(4));
                    let x = toy::choke(toy::brass(0.5, 620.0, 359), 0.09, 0.06);
                    self.own(x, t, 0.56, pan)?;
                    self.tom(0, t, 0.8, 0.14)?;
                }
                "dk_slow" => self.slow_claps(e.f(3)),
                "dk_break" => {
                    self.aside(toy::spring(0.4, 361), t, 0.22, me);
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// `x` going across the picture from the pan `a` to `b`.
    fn across(&mut self, x: Vec<f64>, t: f64, g: f64, a: f64, b: f64) {
        let n = x.len().max(2) as f64;
        let y: Vec<f64> = x.iter().enumerate().map(|(i, v)| v * i as f64 / n).collect();
        let x = x.iter().zip(&y).map(|(v, w)| v - w).collect();
        self.aside(x, t, g, a);
        self.aside(y, t, g, b);
    }

    /// It falls over backwards at `t`: down its toms; and there it lies until `until` and claps at the sky.
    fn topples(&mut self, t: f64, until: f64) -> Played {
        let (beat, s) = (self.beat, self.s16);
        for (i, tone) in [5, 4, 3, 2, 1, 0].into_iter().enumerate() {
            let at = t + i as f64 * s * 2.0 / 3.0;
            self.tom(tone, at, 0.95 - 0.04 * i as f64, 0.16)?;
        }
        self.foot(t + beat, 1.0)?;
        self.aside(toy::skin(95.0, 0.2, 0.5, 371), t + beat, 0.34, self.pan);
        for (i, b) in SKY_CLAPS.into_iter().enumerate() {
            let at = t + b * beat;
            if at < until - 0.02 {
                let x = self.once("thin", 0.0, || {
                    synth::hp(&toy::choke(toy::brass(0.25, 980.0, 372), 0.07, 0.05), 1200.0, FILTER_O)
                });
                self.own(x, at, 0.56 - 0.09 * i as f64, self.pan)?;
            }
        }
        // and the key runs down
        let mut at = t + 1.1 * beat;
        let mut gap = 0.5 * s;
        while at < until {
            let x = self.once("one click", 640.0, || toy::click(640.0));
            self.aside(x, at, 0.16, self.pan);
            at += gap;
            gap *= 1.22;
        }
        Ok(())
    }

    /// Three slow claps at the viewer: lonely, and dry.
    fn slow_claps(&mut self, first: f64) {
        let beat = self.beat;
        for i in 0..3 {
            let t = self.on_beat(first + i as f64 * beat);
            let x = self.once("dry", 0.0, || toy::choke(toy::brass(0.5, 460.0, 381), 0.06, 0.04));
            self.aside(x, t, 0.46, 0.0);
            let x = self.once("snare", 0.0, toy::snare);
            self.aside(x, t, 0.12, 0.0);
        }
        self.give_way(vec![
            (first - 0.5 * beat, 1.0),
            (first - 0.06, 0.16),
            (first + 2.6 * beat, 0.16),
            (first + 3.0 * beat, 1.0),
        ]);
    }

    /// Everything that sounds already is as loud as `points` say.
    fn give_way(&mut self, points: Vec<(f64, f64)>) {
        self.rides.push(Ride(points));
    }

    /// The same, for the length of the special `w`: broken off, the band is back at once.
    fn gives_way_in(&mut self, w: Turn, points: Vec<(f64, f64)>) {
        let r = Ride(points);
        self.rides.push(if w.broken || w.z >= self.t_ko - 0.02 {
            r.cut(w.z, if w.broken { 0.3 } else { 0.01 })
        } else {
            r
        });
    }

    // ---- HEAD EMPTY

    /// The little one gets into the enemy's glass, and the sound is as small as it is.
    fn head_empty(&mut self) -> Played {
        let (beat, s) = (self.beat, self.s16);
        for e in self.mine.clone() {
            if e.kind != "dka_start" {
                continue;
            }
            let w = self.turn(e);
            let t = w.a;
            // off comes the hat; tiny feet; a leap
            self.aside(toy::pop(240.0, 700.0, 0.10), t, 0.42, self.pan);
            self.key(t + 0.25 * beat, t + 0.75 * beat, 3, 1700.0, 0.20);
            for i in 0..4 {
                let f = self.chord(t, 79, i % 2)?;
                let x = self.once("tiny foot", f, || toy::toy_drum(f, false, 401));
                self.aside(x, t + beat + i as f64 * s, 0.32 + 0.04 * i as f64, self.pan);
            }
            self.aside(
                synth::whoosh(0.5 * beat, 500.0, 3200.0, true, 402),
                t + 2.0 * beat,
                0.32,
                0.0,
            );
            let snap = self.in_turn(w, "dka_snap").first().map(|q| self.on_beat(q.t));
            let Some(plop) = self.in_turn(w, "dka_in").first().copied() else {
                self.gives_way_in(w, vec![(t, 1.0), (t + 0.2, 0.5), (w.z, 0.5), (w.z + 0.2, 1.0)]);
                continue;
            };
            let at = self.on_beat(plop.t);
            let pan = pan_of(plop.f(3), plop.f(4));
            self.aside(toy::plop(), at, 0.52, pan);
            self.key(at + 0.10, at + 0.10 + 0.32 * beat, 4, 1900.0, 0.22);
            let end = snap.unwrap_or(w.z).min(self.t_ko);
            self.tins.push((at, end));
            self.gives_way_in(
                w,
                vec![
                    (t, 1.0),
                    (t + 0.15, 0.55),
                    (at, 0.55),
                    (at + 0.02, 1.0),
                    // half a beat to hold its breath in
                    (end - 0.5 * beat, 1.0),
                    (end - 0.5 * beat + 0.04, 0.25),
                    (end - 0.004, 0.25),
                    (end, 1.0),
                ],
            );
            self.marches(w)?;
        }
        Ok(())
    }

    /// The enemy is a toy: a step a beat, a music box, a tiny splash on every "and". And the SNAP.
    fn marches(&mut self, w: Turn) -> Played {
        let beat = self.beat;
        for (n, e) in self.in_turn(w, "dka_step").into_iter().enumerate() {
            let t = self.on_beat(e.t);
            let f = if n % 2 == 0 {
                self.chord(t, 62, 0)?
            } else {
                self.fifth(t, 62)?
            };
            let x = self.once("toy", f + 5000.0 * (n % 2) as f64, || {
                toy::toy_drum(f, n % 2 == 1, 411 + (n % 2) as u64)
            });
            self.own(x, t, 0.62, 0.0)?;
            // up the chord, and down
            let tone = [0, 2, 3, 2, 4, 3][n % 6];
            for (i, tone, g) in [(0, tone, 0.36), (3, tone + 1, 0.18)] {
                let f = self.chord(t, 79, tone)?;
                let x = self.once("tine", f, || toy::tine(f));
                self.aside(x, t + i as f64 * self.s16, g, 0.15);
            }
            for i in 0..4 {
                self.tick(t + i as f64 * self.s16, 0.6)?;
            }
        }
        for e in self.in_turn(w, "dka_clap") {
            let pan = pan_of(e.f(4), e.f(5));
            let x = self.once("splash", 0.0, || toy::choke(toy::brass(0.3, 2100.0, 412), 0.09, 0.06));
            self.aside(x, self.on_beat(e.t), 0.26, pan);
        }
        for e in self.in_turn(w, "dka_bump") {
            let pan = pan_of(e.f(3), e.f(4));
            self.aside(toy::tok(210.0), e.t, 0.48, pan);
            let f = self.chord(e.t, 91, 0)?;
            self.aside(toy::tine(1.06 * f), e.t + 0.01, 0.22, pan);
        }
        for e in self.in_turn(w, "dka_snap") {
            let (t, pan) = (self.on_beat(e.t), pan_of(e.f(3), e.f(4)));
            if e.i(6) == 0 {
                // they march past: tsk
                let x = self.once("tsk", 0.0, toy::tsk);
                self.aside(x, t, 0.42, pan);
                self.aside(toy::shiver(0.35, 413), t + 0.1, 0.24, pan);
                continue;
            }
            // SNAP
            self.clap(t, 1.0, 0.5, pan)?;
            let x = toy::brass(0.5, 330.0, 414);
            self.fx(x, t, 0.48, pan);
            let x = self.once("snare", 0.0, toy::snare);
            self.fx(x, t, 0.30, pan);
            let f = self.chord(t, 45, 0)?;
            self.fx(toy::giant(f, 0.3, 415), t, 0.42, pan);
            // the little one is back under its hat
            let back = self.on_beat(t + 1.5 * beat);
            if back < self.t_ko {
                self.tok(1, back, 0.45, self.pan)?;
                self.aside(toy::pop(620.0, 260.0, 0.08), back, 0.16, self.pan);
            }
        }
        for e in self.in_turn(w, "dka_pop") {
            let pan = pan_of(e.f(3), e.f(4));
            self.aside(toy::cork(), e.t, 0.46, pan);
            self.aside(synth::whoosh(0.35, 600.0, 4200.0, true, 416), e.t + 0.03, 0.22, 0.0);
        }
        Ok(())
    }

    // ---- HAT TRICK

    /// The ring is the hat: one giant drum, tuned to the chord.
    fn hat_trick(&mut self) -> Played {
        let beat = self.beat;
        for e in self.mine.clone() {
            if e.kind != "dkb_start" {
                continue;
            }
            let w = self.turn(e);
            let t = w.a;
            let live = |at: f64| at < w.z - 0.01;
            // a hop into its corner, and it sits down; off comes the hat, and a skin is pulled tight over the floor
            let f = self.chord(t, 36, 0)?;
            self.aside(toy::pop(170.0, 460.0, 0.16), t, 0.42, self.pan);
            self.foot(t, 0.8)?;
            self.aside(toy::skin(130.0, 0.14, 0.6, 501), t + 0.75 * beat, 0.34, self.pan);
            self.aside(toy::pop(240.0, 700.0, 0.10), t + beat, 0.38, self.pan);
            if live(t + 1.1 * beat) {
                self.aside(toy::pedal(f, 2.0 * f, 1.4 * beat, 502), t + 1.1 * beat, 0.70, 0.0);
            }
            // as every drummer counts in
            for (i, b) in [2.0, 3.0].into_iter().enumerate() {
                let at = t + b * beat;
                if live(at) {
                    let f = if i == 0 {
                        self.fifth(at, 62)?
                    } else {
                        self.chord(at, 62, 0)?
                    };
                    self.aside(toy::log(f, 503), at, 0.80, 0.0);
                }
            }
            let wild: Vec<i64> = self.in_turn(w, "dkb_wild").iter().map(|q| q.i(3)).collect();
            for e in self.in_turn(w, "dkb_hit") {
                let (t, pan) = (self.on_beat(e.t), pan_of(e.f(4), e.f(5)));
                // right: the root; left: the fifth
                let f = if e.i(7) == 1 {
                    self.chord(t, 36, 0)?
                } else {
                    self.fifth(t, 36)?
                };
                let x = self.once("giant", f, || toy::giant(f, 0.62, 511));
                let g = if e.i(6) == 0 { 1.0 } else { 0.86 };
                self.great(x, t, g, 0.7 * pan)?;
                if e.i(6) == 0 {
                    let x = self.once("snare", 0.0, toy::snare);
                    self.aside(x, t, 0.24, pan);
                }
                if wild.contains(&e.i(3)) {
                    // on the hoop instead
                    self.aside(toy::log(520.0, 512), t, 0.5, pan);
                }
            }
            self.rolls(w)?;
            self.boom(w)?;
            for e in self.in_turn(w, "dkb_land") {
                let t = self.on_beat(e.t);
                self.aside(toy::skin(150.0, 0.16, 0.9, 513), t, 0.50, pan_of(e.f(3), e.f(4)));
            }
            // the skin opens; the hat goes back on
            let booms = self.in_turn(w, "dkb_boom").first().map(|q| self.on_beat(q.t));
            if booms.is_some() && live(t + 13.6 * beat) {
                self.aside(
                    toy::pedal(2.0 * f, 1.1 * f, 1.1 * beat, 514),
                    t + 13.6 * beat,
                    0.40,
                    0.0,
                );
            }
            if !w.broken && w.z < self.t_ko - 0.02 {
                self.tok(1, w.z, 0.5, self.pan)?;
            }
            let end = booms.unwrap_or(w.z);
            let mut points = vec![(t, 1.0), (t + 1.5 * beat, 0.5), (end - 0.004, 0.5)];
            if booms.is_some() {
                points.extend([(end, 0.22), (end + 1.0 * beat, 0.30), (end + 2.0 * beat, 1.0)]);
            } else {
                points.push((end + 0.3, 1.0));
            }
            self.gives_way_in(w, points);
        }
        Ok(())
    }

    /// The roll: tap by tap up the chord, louder and louder. After it there is nothing at all, until the last stroke.
    fn rolls(&mut self, w: Turn) -> Played {
        let beat = self.beat;
        let Some(e) = self.in_turn(w, "dkb_roll").first().copied() else {
            return Ok(());
        };
        let (from, to) = (self.on_beat(e.t), self.on_beat(e.f(4)));
        for e in self.in_turn(w, "dkb_tap") {
            let t = self.on_beat(e.t);
            let i = e.i(3).clamp(0, 7) as usize;
            let u = i as f64 / 7.0;
            let f = self.chord(t, 38, i / 2)?;
            let x = self.once("tap", f, || toy::giant(f, 0.22, 521));
            self.great(x, t, 0.38 + 0.34 * u, pan_of(e.f(4), e.f(5)))?;
        }
        // under it, on the root, the sticks go too fast to count
        let step = beat / 8.0;
        let n = ((to - from) / step).round() as usize;
        for i in 0..n {
            let at = from + i as f64 * step;
            if at < w.z - 0.01 {
                let u = i as f64 / n as f64;
                let f = self.chord(from, 38, 0)?;
                let x = self.once("rolled", f, || toy::skin(2.0 * f, 0.10, 0.9, 522));
                let pan = if i % 2 == 0 { -0.25 } else { 0.25 };
                self.own(x, at, 0.12 + 0.24 * u * u, pan)?;
            }
        }
        Ok(())
    }

    /// Both sticks: BOOM.
    fn boom(&mut self, w: Turn) -> Played {
        for e in self.in_turn(w, "dkb_boom") {
            let t = self.on_beat(e.t);
            let f = self.chord(t, 31, 0)?;
            let fifth = self.fifth(t, 43)?;
            let k = self.chord(t, 33, 0)?;
            let kick = self.once("kick", k, || toy::kick(k));
            let snare = self.once("snare", 0.0, toy::snare);
            let low = toy::giant(f, 1.5, 531);
            // (the octave and the fifth are what a phone can play of it)
            let (high, fifth) = (toy::giant(2.0 * f, 1.1, 533), toy::giant(fifth, 0.9, 532));
            let x = toy::as_one(&[(&low, 1.0), (&high, 0.9), (&fifth, 0.45), (&kick, 0.5), (&snare, 0.45)]);
            self.own(low, t, 0.55, 0.0)?;
            self.fx(x, t, 1.5, 0.0);
        }
        Ok(())
    }

    // ---- ROUND OF APPLAUSE

    /// The music dies, the crowd claps it awake, and somebody bigger claps.
    fn applause(&mut self) -> Played {
        for e in self.mine.clone() {
            if e.kind != "dkc_start" {
                continue;
            }
            let w = self.turn(e);
            self.runs_down(w)?;
            self.wakes(w)?;
            self.crash(w)?;
            let (t, beat) = (w.a, self.beat);
            let mut points = vec![
                (t, 1.0),
                (t + 2.5 * beat, 0.07),
                (t + 8.9 * beat, 0.07),
                (t + 9.0 * beat, 0.30),
                (t + 12.0 * beat, 0.75),
            ];
            if let Some(c) = self.in_turn(w, "dkc_crash").first() {
                let c = self.on_beat(c.t);
                points.extend([
                    (c - 0.004, 0.75),
                    (c, 0.20),
                    (c + 1.6 * beat, 0.32),
                    (w.z.max(c + 2.0 * beat), 1.0),
                ]);
            } else {
                points.extend([(w.z, 0.75), (w.z + 0.3, 1.0)]);
            }
            points.dedup_by(|b, a| b.0 <= a.0);
            self.gives_way_in(w, points);
        }
        Ok(())
    }

    /// It stops in the middle of a clap: its groove falls to pieces, one drum after the other, and its tail taps on alone.
    fn runs_down(&mut self, w: Turn) -> Played {
        let (t, beat) = (w.a, self.beat);
        let live = |at: f64| at < w.z - 0.01;
        let x = toy::choke(toy::brass(0.3, 520.0, 601), 0.10, 0.08);
        self.own(x, t, 0.34, self.pan)?;
        for (b, g) in [(0.0, 0.8), (1.0, 0.55), (2.0, 0.28)] {
            if live(t + b * beat) {
                self.foot(t + b * beat, g)?;
            }
        }
        for (b, g) in [(0.5, 0.7), (1.5, 0.4)] {
            if live(t + b * beat) {
                self.tail(t + b * beat, g)?;
            }
        }
        if live(t + 1.25 * beat) {
            self.tom(0, t + 1.25 * beat, 0.45, 0.16)?;
        }
        // the key runs down
        let (mut at, mut gap) = (t + 0.15 * beat, 0.12 * beat);
        while at < t + 2.4 * beat && live(at) {
            let x = self.once("one click", 700.0, || toy::click(700.0));
            self.aside(x, at, 0.20, self.pan);
            at += gap;
            gap *= 1.3;
        }
        for (b, g) in LAST_TOKS.into_iter().zip([0.62, 0.42]) {
            if live(t + b * beat) {
                self.tok(1, t + b * beat, g, self.pan)?;
            }
        }
        Ok(())
    }

    /// The crowd claps on 1 and 3, and nothing happens; it shows them; they clap on 2 and 4, and the key turns: a bigger one.
    fn wakes(&mut self, w: Turn) -> Played {
        let beat = self.beat;
        for e in self.in_turn(w, "dkc_eye") {
            let x = self.once("one click", 1400.0, || toy::click(1400.0));
            self.aside(x, e.t, 0.32, self.pan);
            // it shakes its head
            for i in 0..2 {
                let x = self.once("tsk", 0.0, toy::tsk);
                self.aside(x, e.t + (0.22 + 0.22 * i as f64) * beat, 0.30, self.pan);
            }
            for b in FOOT_TAPS {
                let at = w.a + b * beat;
                if at < w.z - 0.01 {
                    let f = self.fifth(at, 48)?;
                    let x = self.once("tap of a foot", f, || toy::skin(f, 0.10, 0.6, 611));
                    self.aside(x, at, 0.34, self.pan);
                }
            }
        }
        let mut right = 0usize;
        for e in self.in_turn(w, "dkc_crowd") {
            let t = self.on_beat(e.t);
            if e.i(4) == 0 {
                self.crowd(t, 0.36, 22)?;
                continue;
            }
            // the crowd is the snare now; and with each clap the key of the bigger one turns, up the chord
            self.crowd(t, 0.34 + 0.03 * right as f64, 30)?;
            let f = self.chord(t, 45, right.min(6))?;
            let x = toy::big_ratchet(3, 0.10, f, 612 + right as u64);
            self.aside(x, t + 0.02, 0.36, 0.25);
            let k = self.chord(t, 33, 0)?;
            let x = self.once("kick", k, || toy::kick(k));
            self.aside(x, t, 0.22 + 0.04 * right as f64, 0.0);
            right += 1;
        }
        for e in self.in_turn(w, "dkc_rise") {
            let f = self.chord(e.t, 31, 0)?;
            let long = (e.f(3) - e.t).clamp(0.3, 2.0);
            self.aside(toy::pedal(0.6 * f, f, long, 613), e.t, 0.30, 0.2);
        }
        for e in self.in_turn(w, "dkc_plates") {
            let long = (e.f(3) - e.t).clamp(0.3, 2.0);
            // from both sides of the phone
            for (i, pan) in [-0.8, 0.8].into_iter().enumerate() {
                self.aside(synth::whoosh(long, 180.0, 1600.0, true, 614 + i as u64), e.t, 0.42, pan);
                let mut x = toy::brass(0.9 * long, 190.0, 616 + i as u64);
                x.reverse();
                self.aside(x, e.t, 0.20, pan);
            }
        }
        Ok(())
    }

    /// They stop: a beat of nothing. CRASH; that one rings out.
    fn crash(&mut self, w: Turn) -> Played {
        let beat = self.beat;
        let crash = self.in_turn(w, "dkc_crash").first().copied();
        for e in self.in_turn(w, "dkc_lock") {
            let t = self.on_beat(e.t);
            // clunk
            self.aside(toy::big_ratchet(1, 0.05, 330.0, 621), t, 1.1, 0.0);
            self.aside(toy::choke(toy::brass(0.5, 190.0, 628), 0.05, 0.06), t, 0.7, 0.0);
        }
        let Some(e) = crash else {
            return Ok(());
        };
        let t = self.on_beat(e.t);
        let pan = 0.5 * pan_of(e.f(3), e.f(4));
        let g = if e.i(5) == 0 { 0.85 } else { 1.0 };
        // two plates as tall as the ring, one a little lower than the other, and a drum under them
        for (lo, s, side) in [(118.0, 622, -0.35), (131.0, 623, 0.35)] {
            self.fx(toy::brass(3.4, lo, s), t, 0.62 * g, side);
        }
        self.clap(t, 1.0, 1.2, pan)?;
        let f = self.chord(t, 31, 0)?;
        let k = self.chord(t, 33, 0)?;
        let kick = self.once("kick", k, || toy::kick(k));
        let x = toy::as_one(&[
            (&toy::giant(f, 1.9, 624), 1.0),
            (&toy::giant(2.0 * f, 1.4, 629), 0.6),
            (&kick, 0.6),
        ]);
        self.fx(x, t, 0.95 * g, 0.0);
        for e in self.in_turn(w, "dkc_open") {
            // the enemy peels off, as thin as paper
            let f = self.chord(e.t, 57, 0)?;
            self.aside(toy::sheet(f, 8.5, 1.75 * beat, 625), e.t, 0.32, pan);
        }
        for e in self.in_turn(w, "dkc_finger") {
            self.aside(synth::whoosh(0.3, 250.0, 1100.0, true, 626), e.t, 0.3, self.pan);
            let at = e.f(3);
            if at <= self.t_ko {
                let f = self.chord(at, 57, 0)?;
                self.aside(toy::big_ratchet(3, 0.14, f, 627), at - 0.02, 0.44, self.pan);
            }
        }
        for e in self.in_turn(w, "dkc_round") {
            let f = self.chord(e.t, 60, 0)?;
            self.aside(toy::pop(f, 2.0 * f, 0.10), e.t, 0.42, pan_of(e.f(3), e.f(4)));
        }
        Ok(())
    }

    // ---- into the mix

    /// What sounds already makes room; then all of its own; then the silences are cut.
    fn perform(self, mix: &mut Mix) {
        let all = names(mix);
        let stills = self.stills();
        let aside = Ride(vec![
            (self.t0 - 0.02, 1.0),
            (self.t0, ASIDE),
            (self.t_ko - 0.03, ASIDE),
            (self.t_ko - 0.01, 1.0),
        ]);
        for name in all.iter().filter(|n| *n != "fx") {
            if DRUMMERS.contains(&name.as_str()) {
                // (for the whole fight: the toy is the kit)
                aside.on(mix.bus_mut(name));
            }
            let bus = mix.gives_way(name);
            for r in &self.rides {
                r.on(bus);
            }
            for &(a, z) in &self.tins {
                tin(mix.bus_mut(name), a, z);
            }
        }
        for s in self.struck {
            mix.place(&s.bus, &Sig::Mono(s.x), s.t, s.g, s.pan);
        }
        silence(mix, &stills);
    }
}

/// Every bus of `mix` is silent through `stills`.
fn silence(mix: &mut Mix, stills: &[Ride]) {
    if stills.is_empty() {
        return;
    }
    for name in names(mix) {
        let bus = mix.gives_way(&name);
        for r in stills {
            r.on(bus);
        }
    }
}

impl DrumsSound {
    /// Whether it fights in its second form here.
    pub(super) fn wound_up(&self, ctx: &MusicCtx) -> bool {
        when::second_form(&ctx.rec.events, self.k)
    }

    /// The fight.
    pub(super) fn wind_up(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mut toy = Toy::new(self, ctx);
        toy.groove()?;
        toy.trap()?;
        toy.head_empty()?;
        toy.hat_trick()?;
        toy.applause()?;
        toy.perform(mix);
        Ok(())
    }

    /// The silences once more: the ring's own sounds (a rope, a bump) came into the mix after them.
    fn hush_the_ring(&self, ctx: &MusicCtx, mix: &mut Mix) {
        silence(mix, &Toy::new(self, ctx).stills());
    }

    /// Its name on the VS card: a stamp of both feet; and VS is its clap.
    pub(super) fn wind_up_card(&self, ctx: &MusicCtx, mix: &mut Mix, t: f64) -> Played {
        let title = ctx.show.grid.title;
        let vs = if ctx.ff.opening().is_some_and(|o| o.together) {
            title[2]
        } else {
            title[1]
        };
        let mut toy = Toy::new(self, ctx);
        toy.foot(t, 1.0)?;
        toy.floor_tom(t, 0.9)?;
        toy.tom(2, t, 0.6, 0.3)?;
        let to = if vs > t { vs } else { t + toy.beat };
        toy.key(t + 0.35 * toy.beat, to - 0.04, 4, 950.0, 0.16);
        toy.clap(vs, 1.0, 0.55, 0.0)?;
        toy.place(mix);
        Ok(())
    }

    /// 3, 2, 1: the key turns, a quarter each; FIGHT! is a clap.
    pub(super) fn wind_up_count(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mut toy = Toy::new(self, ctx);
        let count = ctx.show.grid.count.map(|c| c.0);
        for (i, &t) in count.iter().take(3).enumerate() {
            let f = toy.chord(t, 74, i)?;
            let x = toy::ratchet(5 + i, when::JERK, f, 1.35);
            toy.own(x.clone(), t, 0.42, 0.0)?;
            toy.fx(x, t, 0.20, 0.0);
            toy.floor_tom(t + when::JERK, 0.45 + 0.1 * i as f64)?;
        }
        toy.clap(count[3], 1.0, 0.7, 0.0)?;
        toy.place(mix);
        Ok(())
    }

    /// It has lost: its spring jumps out, the key rolls off and falls over, the little one claps for it, once, and drags the key away.
    pub(super) fn wind_up_lost(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        self.hush_the_ring(ctx, mix);
        let grid = &ctx.show.grid;
        let l = when::lost(ctx.show.t_hs, grid.beat, grid.t_glide);
        let mut toy = Toy::new(self, ctx);
        toy.fx(toy::spring(1.1, 701), l.spring, 0.55, 0.0);
        toy.fx(toy::brass(0.7, 520.0, 702), l.spring, 0.25, 0.0);
        let f = toy.chord(l.rolls, 88, 0)?;
        toy.fx(toy::coin((l.falls - l.rolls).max(0.3), f, 703), l.rolls, 0.55, 0.2);
        toy.fx(toy::pop(240.0, 700.0, 0.10), l.lifts, 0.50, 0.0);
        let x = toy::choke(toy::brass(0.3, 2100.0, 412), 0.09, 0.06);
        toy.fx(x, l.clap, 0.50, 0.0);
        toy.fx(toy::ratchet(2, 0.07, 1200.0, 1.0), l.grabs, 0.80, 0.2);
        let long = (l.gone - l.grabs - 0.15).max(0.3);
        toy.across(toy::drag(long, 4, 704), l.grabs + 0.12, 0.42, 0.6, 0.1);
        toy.place(mix);
        Ok(())
    }

    /// The winner's words slam in: one clap.
    pub(super) fn wind_up_wins(&self, ctx: &MusicCtx, mix: &mut Mix, tw: f64) -> Played {
        self.hush_the_ring(ctx, mix);
        let mut toy = Toy::new(self, ctx);
        (toy.bus, toy.up) = ("solo".to_string(), SOLO);
        let s = toy.s16;
        toy.tom(3, tw - 2.0 * s, 0.7, 0.12)?;
        toy.tom(1, tw - s, 0.85, 0.12)?;
        toy.clap(tw, 1.0, 0.7, 0.0)?;
        toy.place(mix);
        Ok(())
    }

    /// Its solo is on the flat enemy: a ride cymbal, its feet under it, the little one's claps on 2 and 4; and it runs down.
    pub(super) fn wind_up_solo(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let grid = &ctx.show.grid;
        let won = when::won(ctx.show.t_hs, grid.beat, grid.t_glide);
        let mut toy = Toy::new(self, ctx);
        (toy.bus, toy.up) = ("solo".to_string(), SOLO);
        let beat = toy.beat;
        // the tail flips it up, and it lands on its stand
        toy.tok(0, won.flip, 0.6, 0.0)?;
        toy.fx(
            synth::whoosh(0.8 * beat, 600.0, 4200.0, true, 711),
            won.flip + 0.03,
            0.40,
            0.0,
        );
        let f = toy.chord(won.on, 84, 0)?;
        toy.own(toy::ride(f, 712), won.on, 0.62, 0.1)?;
        toy.foot(won.on, 0.8)?;
        for (i, &(t, loud)) in won.strokes.iter().enumerate() {
            let f = toy.chord(t, 84, 0)?;
            let which = i % 2;
            let x = toy.once("ride", f + 9000.0 * which as f64, || toy::ride(f, 712 + which as u64));
            toy.own(x, t, 0.46 * loud, 0.1)?;
            if loud >= 0.7 {
                // feathered: the feet go on
                if ((t - won.on) / beat).round() as i64 % 2 == 0 {
                    toy.foot(t, 0.62 * loud)?;
                } else {
                    toy.floor_tom(t, 0.5 * loud)?;
                }
            }
        }
        for (i, &t) in won.claps.iter().enumerate() {
            let x = toy.once("splash", 0.0, || toy::choke(toy::brass(0.3, 2100.0, 412), 0.09, 0.06));
            toy.own(x, t, 0.26, 0.3)?;
            if i % 2 == 1 {
                toy.tail(t + 0.667 * beat, 0.45)?;
            }
        }
        // the key: slower and slower
        let (mut t, mut gap) = (won.on, 0.5 * beat);
        while t < won.stops {
            toy.tick(t, 0.8)?;
            t += gap;
            if t > won.slows {
                gap *= 1.25;
            }
        }
        let x = toy::click(900.0);
        toy.own(x, won.stops, 0.24, 0.0)?;
        // one eye opens
        toy.fx(toy::click(1700.0), won.eye, 0.45, 0.0);
        toy.place(mix);
        Ok(())
    }

    /// It is wound up again.
    pub(super) fn wind_up_again(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mut toy = Toy::new(self, ctx);
        let (to, beat) = (ctx.show.grid.t_glide, toy.beat);
        let f = toy.chord(to - 1.5 * beat, 74, 0)?;
        toy.fx(toy::ratchet(12, 1.5 * beat, f, 0.75), to - 1.5 * beat, 0.75, 0.0);
        toy.place(mix);
        Ok(())
    }
}

impl Toy<'_, '_> {
    /// Its sounds straight into the mix (outside the fight nothing gives way to them).
    fn place(self, mix: &mut Mix) {
        for s in self.struck {
            mix.place(&s.bus, &Sig::Mono(s.x), s.t, s.g, s.pan);
        }
    }
}

#[cfg(test)]
mod tests;
