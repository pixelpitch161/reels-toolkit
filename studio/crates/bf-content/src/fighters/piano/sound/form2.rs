//! PIANO's part, form 2: *Für Elise* as far as the C, and then not the A.
//!
//! The red key is the A of the tune, and the tune is always in the fight's key: its A is the home note of whatever the band
//! plays ([`shift`]). It plays in minor whatever the theme does, because the bars it plays in have its chords and not the
//! theme's ([`chords`]): the fifth with a seventh under the tune, which has no home note either. So nobody plays the A until
//! somebody plays it: not the Piano, not the band under it, and not the composer, who writes it nothing (`composer2/idiom/keys.rs`).
//!
//! What it plays is what the fight engine says (`bf_sim::brain::piano`): a key under its foot is a note, a hammer that lands
//! on the enemy is the left hand, the wrong key is two at once. The band is turned down under every tune and is not there at
//! all where it does not dare ([`silences`]). One sound to an event: its notes go on its own track, as loud as the notes of a
//! written tune are; felt, wood and the rest go to the shared effects. What it does before and after the fight is in [`ends`].

use std::collections::BTreeMap;

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::grid::Grid;
use bf_core::harmony::Harmony;
use bf_core::recording::Recording;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Ride, Sig};
use bf_sound::music::MusicCtx;
use bf_sound::music::player::{TUNE_GAIN, note_level};
use bf_sound::synth;
use bf_sound::traits::Played;
use bf_sound::voice::engine2::play::{Pedals, Play};

use super::super::{ending, holes, keys as key};
use super::{H, noises};

mod ends;
#[cfg(test)]
mod tests;

pub(super) use ends::{count_in, fall_apart, last_bar, stinger, title_blast};

/// The band, and the enemy's track, under a tune; the same where the song is the old one ("Classic"), whose chords stay the
/// theme's: farther down, because they were not written for it.
const UNDER: [f64; 2] = [0.75, 0.5];
const UNDER_CLASSIC: [f64; 2] = [0.3, 0.3];
/// The band while a long hole goes on and on, and at the end of the line after the A.
const FAR: f64 = 0.2;
const AWAY: f64 = 0.25;

/// Half steps from the notes as they are written here and in the fight engine, in A minor, to the fight's key: -6 to 5, so
/// that the highest of them (the E, 76) is never over 81.
fn shift(key_pc: i32) -> i32 {
    (key_pc - 9 + 6).rem_euclid(12) - 6
}

/// The left hand: what a small hammer from this key plays when it lands, an octave under the tune.
fn left(k: i64) -> i32 {
    match k {
        key::E | key::DS => 64,
        key::D => 62,
        _ => 59,
    }
}

/// The wrong key, stamped on so hard that its neighbour goes down too.
fn sour(k: i64) -> [i32; 2] {
    match k {
        key::C => [60, 61],
        key::D => [62, 63],
        key::E => [63, 64],
        key::F => [65, 66],
        key::G => [66, 67],
        _ => [59, 60],
    }
}

/// The A in three octaves: the note, and how loud, dB.
const HOME: [(i32, f64); 3] = [(69, 3.0), (57, 2.0), (45, 2.0)];
/// How it dares: the A and the one under it.
const DARED: [i32; 2] = [69, 45];

/// What three heads sound like (Hz).
const HEADS: [f64; 3] = [392.0, 466.0, 523.0];

/// *The Entertainer*: how long its six notes are, in beats (the last one is left to ring); what the left hand has under them:
/// beats after which of the six, and the notes; and the chord at the end.
const RAG: [f64; 6] = [0.5, 0.9, 0.5, 0.9, 0.5, 2.6];
const RAG_LEFT: [(i64, f64, &[i32]); 4] = [
    (0, 0.0, &[48]),
    (1, 0.5, &[52, 55, 60]),
    (3, 0.0, &[43, 55]),
    (4, 0.0, &[55, 58, 60]),
];
/// Its two notes before the first beat: the lid claps on the second.
const PICKUP: [i32; 2] = [62, 63];
const RAG_END: [i32; 4] = [48, 64, 67, 72];

/// The piece goes on: its left hand, in beats after the A.
const ON: [(f64, i32); 8] = [
    (0.5, 52),
    (1.0, 57),
    (3.0, 40),
    (3.5, 52),
    (4.0, 56),
    (6.0, 45),
    (6.5, 52),
    (7.0, 57),
];

/// Whether the PIANO on side `k` is the one that does not dare.
pub(super) fn dares_not(ctx: &MusicCtx, k: usize) -> bool {
    ending::second_form(&ctx.rec.events, k)
}

/// What fighter `k` did in the fight, up to the K.O.
fn deeds<'a>(ctx: &MusicCtx<'a>, k: usize) -> Vec<&'a Event> {
    let over = ctx.show.t_ko + 0.01;
    ctx.rec
        .events
        .iter()
        .take_while(|e| e.t <= over)
        .filter(|e| e.who() == Some(k))
        .collect()
}

/// When the first event of one of `kinds` after `t` is.
fn next(deeds: &[&Event], kinds: &[&str], t: f64) -> Option<f64> {
    deeds
        .iter()
        .find(|e| e.t > t + 1e-9 && kinds.contains(&e.kind.as_str()))
        .map(|e| e.t)
}

// ------------------------------------------------------------------ the chords

/// A chord by its steps over the home note, and what kind it is.
type Chord = (i32, &'static str);
/// The fifth with its seventh, the third, the seventh with its seventh, and home.
const FIFTH: Chord = (7, "7");
const THIRD: Chord = (3, "");
const SEVENTH: Chord = (10, "7");
const HOME_CHORD: Chord = (0, "m");

fn named((steps, kind): Chord, key_pc: i32) -> String {
    const N: [&str; 12] = ["C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B"];
    format!("{}{kind}", N[(key_pc + steps).rem_euclid(12) as usize])
}

/// The bar `t` is in (an event comes up to a frame after its beat).
fn bar_of(t: f64, grid: &Grid) -> usize {
    ((t + 0.02) / grid.bar).max(0.0) as usize
}

/// Which chord fighter `k`'s events want in which bar, read from the single notes, so a tune that begins in the middle of a
/// bar or is broken off has the right ones too. Where two things are in a bar the one that weighs more decides.
fn wanted(events: &[Event], k: usize, grid: &Grid) -> BTreeMap<usize, Chord> {
    let mut bars: BTreeMap<usize, (i32, Chord)> = BTreeMap::new();
    let mut say = |t: f64, weight: i32, chord: Chord| {
        let old = bars.entry(bar_of(t, grid)).or_insert((weight, chord));
        if weight > old.0 {
            *old = (weight, chord);
        }
    };
    let mut taps: BTreeMap<usize, i32> = BTreeMap::new();
    for e in events.iter().filter(|e| e.who() == Some(k)) {
        match e.kind.as_str() {
            "pn_note" => say(e.t, 4, FIFTH),
            // while somebody sits on the red key
            "pnr_sit" | "pnr_sink" | "pnr_shut" | "pnr_tick" => say(e.t, 4, FIFTH),
            "pn_hole" | "pn_stamp" => say(e.t, 1, THIRD),
            "pn_dare" | "pn_a" => say(e.t, 5, HOME_CHORD),
            // (its last four taps are the third's)
            "pnc_tap" => *taps.entry(bar_of(e.t, grid)).or_default() += if e.i(3) < 18 { 1 } else { -1 },
            "pnj_key" => say(e.t, 2, THIRD),
            "pnj_shiver" => say(e.t, 3, SEVENTH),
            "pnj_pop" => say(e.t, 4, THIRD),
            // the line goes to the fifth and comes home
            "pnr_plank" => say(
                e.f(6),
                if e.i(7) == 68 { 3 } else { 2 },
                if e.i(7) == 68 { FIFTH } else { HOME_CHORD },
            ),
            _ => {}
        }
    }
    for (bar, n) in taps {
        bars.entry(bar)
            .and_modify(|b| {
                if b.0 < 2 {
                    *b = (2, if n > 0 { SEVENTH } else { THIRD });
                }
            })
            .or_insert((2, if n > 0 { SEVENTH } else { THIRD }));
    }
    bars.into_iter().map(|(bar, (_, chord))| (bar, chord)).collect()
}

/// The bars of the song that have the PIANO's chords and not the theme's: the bar, the chord's name; and the bar of the last A
/// is at home in the theme's own way. Nothing in a fight without its second form.
pub(super) fn chords(rec: &Recording, harmony: &Harmony, grid: &Grid, k: usize) -> Vec<(usize, String)> {
    if !ending::second_form(&rec.events, k) {
        return Vec::new();
    }
    let home = if harmony.scale.contains(&3) {
        HOME_CHORD
    } else {
        (0, "")
    };
    wanted(&rec.events, k, grid)
        .into_iter()
        .chain([(grid.n_bars - 2, home)])
        .map(|(bar, chord)| (bar, named(chord, harmony.key_pc)))
        .collect()
}

/// The bars in which it is the one who plays: the enemy's written part keeps the chords there and has the tune everywhere else.
pub(super) fn bars(rec: &Recording, grid: &Grid, k: usize) -> Vec<usize> {
    let plays = |e: &&Event| {
        matches!(
            e.kind.as_str(),
            "pn_note" | "pn_dare" | "pn_a" | "pnc_tap" | "pnj_key" | "pnj_shiver" | "pnr_sit"
        ) && e.who() == Some(k)
    };
    let mut bars: Vec<usize> = rec
        .events
        .iter()
        .filter(plays)
        .map(|e| e.t)
        .chain(
            // (a plank is a note where it lands)
            rec.events
                .iter()
                .filter(|e| e.kind == "pnr_plank" && e.who() == Some(k))
                .map(|e| e.f(6)),
        )
        .map(|t| bar_of(t, grid))
        .collect();
    bars.sort_unstable();
    bars.dedup();
    bars
}

// ------------------------------------------------------------------ the silences

/// The band is turned down to `band`, the enemy's own track to `foe`, from `a` to `z`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dip {
    a: f64,
    z: f64,
    band: f64,
    foe: f64,
}

impl Dip {
    /// Nobody plays, from `a` to `z`.
    fn silent(a: f64, z: f64) -> Dip {
        Dip::to(a, z, [0.0; 2])
    }

    fn to(a: f64, z: f64, [band, foe]: [f64; 2]) -> Dip {
        Dip { a, z, band, foe }
    }
}

/// Where the band gives way, from what fighter `k` did; `under` is how far down it goes under a tune.
fn silences(deeds: &[&Event], beat: f64, under: [f64; 2]) -> Vec<Dip> {
    let after = |kinds: &[&str], t: f64| next(deeds, kinds, t).unwrap_or(f64::MAX);
    // from the last note there is, `n` steps from here and before `z`, there is nothing until `z`
    let until = |n: usize, z: f64, kind: &str, last: i64| {
        let note = |e: &&&Event| e.kind == kind && e.i(3) == last;
        let last = deeds[n..].iter().take_while(|e| e.t < z).find(note);
        last.map_or(f64::MAX, |e| e.t + 0.5 * beat)
    };
    let mut all = Vec::new();
    for (n, e) in deeds.iter().enumerate() {
        let t = e.t;
        match e.kind.as_str() {
            "pn_round" => all.push(Dip::to(t, e.f(6).min(after(&["pn_drop"], t)), under)),
            "pn_hole" => {
                // to the stamp, or until something breaks it off; in a long one the band comes back far away
                let z = (t + e.f(5)).min(after(&["pn_drop"], t));
                let far = match e.i(4) {
                    holes::POKES => t + (holes::DIES + 0.25) * beat,
                    holes::MINE => t + (holes::CLICK + 1.0) * beat,
                    _ => z,
                };
                all.push(Dip::silent(t, z.min(far)));
                all.push(Dip::to(far, z - beat, [FAR; 2]));
                all.push(Dip::silent(far.max(z - beat), z));
            }
            "pn_dare" => all.push(Dip::to(t, t + dared(deeds, n) * beat, under)),
            "pnc_tap" => all.push(Dip::to(t, t + 0.55 * beat, under)),
            // they have somebody, or they have nothing: a beat of silence either way
            "pnc_clap" => all.push(Dip::silent(t, t + beat)),
            "pnj_open" => all.push(Dip::to(e.f(3) - 0.5 * beat, e.f(3) + 0.5 * beat, under)),
            "pnj_clap" if e.i(5) == 1 => {
                let z = after(&["pnj_pop", "pnj_small", "pnj_end"], t);
                let last = if short(deeds, n) { z } else { until(n, z, "pnj_key", 5) };
                all.push(Dip::to(t, z.min(last), under));
                all.push(Dip::silent(last, z));
            }
            "pnr_start" => {
                let z = after(&["pn_a", "pnr_end"], t);
                let last = until(n, z, "pn_note", 7);
                all.push(Dip::to(t, z.min(last), under));
                all.push(Dip::silent(last, z));
            }
            "pn_a" => {
                let (z, away) = (after(&["pnr_end"], t), t + 6.0 * beat);
                all.push(Dip::to(t, z.min(away), under));
                all.push(Dip::to(away, z.min(t + 8.0 * beat), [AWAY, under[1]]));
            }
            _ => {}
        }
    }
    all.retain(|d| d.z > d.a);
    all
}

/// How long it holds the A it dares to play, in beats: longer every time. `n` is where among its deeds that is.
fn dared(deeds: &[&Event], n: usize) -> f64 {
    let before = deeds[..n].iter().filter(|e| e.kind == "pn_dare").count();
    (1.0 + 0.5 * before as f64).min(3.0)
}

/// Whether the INSIDE JOB under way at deed `n` is the short one.
fn short(deeds: &[&Event], n: usize) -> bool {
    deeds[..n]
        .iter()
        .rev()
        .find(|e| e.kind == "pnj_start")
        .is_some_and(|e| e.i(5) == 1)
}

/// The band's silences: every track but its own and the effects is turned down through them. Under Composed that is the
/// master's work ([`Mix::ride`]), so that it is as loud over the band as every other fighter; the old master knows no such
/// thing, and they are cut out of the tracks.
pub(super) fn give_way(ctx: &MusicCtx, mix: &mut Mix, k: usize, bus: &str) -> Played {
    let composed = ctx.composed_on();
    let under = if composed { UNDER } else { UNDER_CLASSIC };
    let over = ctx.show.t_ko;
    // (an event comes up to a frame after its beat, and the band is on the beat)
    let dips: Vec<Dip> = silences(&deeds(ctx, k), ctx.show.grid.beat, under)
        .into_iter()
        .map(|d| Dip {
            a: ctx.q16(d.a),
            z: if d.z < over { ctx.q16(d.z) } else { over },
            ..d
        })
        .filter(|d| d.a < d.z)
        .collect();
    let foe = ctx.bus_of(&ctx.show.names[1 - k]);
    let names: Vec<String> = mix.bus_names().iter().map(|s| (*s).to_string()).collect();
    for name in names.iter().filter(|n| **n != bus && *n != "fx") {
        let rides: Vec<Ride> = dips
            .iter()
            .map(|d| Ride {
                from: d.a,
                to: d.z,
                gain: if *name == foe { d.foe } else { d.band },
            })
            .collect();
        if composed {
            mix.ride(name, &rides);
        } else {
            Ride::over(&rides, mix.gives_way(name));
        }
    }
    Ok(())
}

// ------------------------------------------------------------------ the notes

/// Where its sounds go.
struct Desk<'a, 'b> {
    ctx: &'a MusicCtx<'b>,
    mix: &'a mut Mix,
    bus: String,
    /// From A minor to the fight's key.
    by: i32,
    beat: f64,
    /// When the fight is over: nothing new starts then.
    over: f64,
}

/// How a note is played: how long in beats, how hard, how loud against a note of a written tune (dB), with the pedal or not,
/// and where from.
#[derive(Clone, Copy)]
struct Touch {
    beats: f64,
    vel: f64,
    db: f64,
    pedal: bool,
    pan: f64,
}

/// Its usual touch: soft, dry, in the middle.
const fn touch(beats: f64, vel: f64, db: f64) -> Touch {
    Touch {
        beats,
        vel,
        db,
        pedal: false,
        pan: 0.0,
    }
}

impl Touch {
    fn rings(self) -> Touch {
        Touch { pedal: true, ..self }
    }

    /// From row `row`: 0 is the left one.
    fn row(self, row: i64) -> Touch {
        Touch { pan: side(row), ..self }
    }
}

/// Where a row of keys is heard.
fn side(row: i64) -> f64 {
    if row == 0 { -0.25 } else { 0.25 }
}

impl<'a, 'b> Desk<'a, 'b> {
    fn new(ctx: &'a MusicCtx<'b>, mix: &'a mut Mix, bus: &str) -> Desk<'a, 'b> {
        Desk {
            by: shift(ctx.harmony.key_pc),
            beat: ctx.show.grid.beat,
            ctx,
            mix,
            bus: bus.to_string(),
            over: f64::MAX,
        }
    }

    /// The key `midi` (in A minor) goes down at `t`.
    fn key(&mut self, midi: i32, t: f64, how: Touch) -> Played {
        if t > self.over + 0.01 {
            return Ok(());
        }
        let dur = (how.beats * self.beat).max(0.05);
        let mut play = Play::plain(f64::from(midi + self.by), dur, how.vel);
        if how.pedal {
            play.pedals = Pedals {
                sustain: 1.0,
                lift: Some(dur),
                ..Pedals::UP
            };
        }
        let x = self.ctx.note_played(H, &play, dur + 0.12)?;
        let gain = TUNE_GAIN * note_level(self.ctx, H, &play, &x)? * dmath::pow(10.0, how.db / 20.0);
        self.mix.place(&self.bus, &Sig::Mono(x.to_vec()), t, gain, how.pan);
        Ok(())
    }

    /// `x` on the shared effects at `t`.
    fn fx(&mut self, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        if t <= self.over + 0.01 {
            self.mix.place("fx", &Sig::Mono(x), t, gain, pan);
        }
    }
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (t.max(0.0) * 1000.0) as u64 % 9973 + 500
}

/// When the hammer that `n`, a stamp, has thrown is gone.
fn lands(deeds: &[&Event], n: usize) -> Option<f64> {
    let id = deeds[n..]
        .iter()
        .take_while(|e| e.t < deeds[n].t + 0.05)
        .find(|e| e.kind == "pn_ham" && e.i(6) == 1)?
        .i(3);
    deeds[n..]
        .iter()
        .find(|e| e.kind == "pn_end" && e.i(3) == id)
        .map(|e| e.t)
}

/// Its part from FIGHT! to the K.O.
pub(super) fn play(ctx: &MusicCtx, mix: &mut Mix, k: usize, bus: &str) -> Played {
    let deeds = deeds(ctx, k);
    let mut d = Desk::new(ctx, mix, bus);
    d.over = ctx.show.t_ko;
    let mut last = None;
    for (n, e) in deeds.iter().enumerate() {
        let t = ctx.q16(e.t);
        match e.kind.as_str() {
            "pn_note" => {
                let (midi, stage, other) = (e.i(6) as i32, e.i(7), e.i(8) == 1);
                // what its other row plays by itself is under the tune, except where that is the tune
                let db = if other && midi < 70 { -5.0 } else { 0.0 };
                let long = if stage == 0 { 0.6 } else { 0.5 };
                d.key(midi, t, touch(long, 0.6, db).row(e.i(5)))?;
            }
            "pn_stamp" => {
                // until its hammer has landed
                let long = lands(&deeds, n).map_or(1.0, |z| ((z - e.t) / d.beat).clamp(0.4, 2.0));
                for m in sour(e.i(4)) {
                    d.key(m, t, touch(long, 0.9, 1.0).row(e.i(3)))?;
                }
            }
            "pn_dare" => {
                for m in DARED {
                    d.key(m, t, touch(dared(&deeds, n), 0.85, 1.0).rings())?;
                }
            }
            "pn_hole" => {
                d.fx(noises::tock(), t, 1.2, 0.0);
                let at = |b: f64| e.t + b * ctx.show.grid.beat;
                // (it may have been broken off by then)
                let broken = next(&deeds, &["pn_drop"], e.t).unwrap_or(f64::MAX);
                let steps: &[(f64, Vec<f64>, f64)] = &match e.i(4) {
                    holes::POKES => vec![
                        (holes::POKE, noises::tok(), 1.0),
                        (holes::DIES, noises::pff(0.2, 420), 0.45),
                    ],
                    holes::MINE => vec![(holes::CLICK, noises::click(), 1.3), (holes::LEG, noises::thwip(), 0.8)],
                    _ => Vec::new(),
                };
                for (b, x, g) in steps {
                    if at(*b) < broken {
                        d.fx(x.clone(), at(*b), *g, 0.0);
                    }
                }
            }
            "pn_snap" => {
                let hard = if e.i(5) == 1 { 1.6 } else { 0.9 };
                d.fx(noises::lid(0.2, seed_at(e.t)), t, hard, side(e.i(3)));
            }
            "hit" => match e.s(7) {
                "key" if last != Some(t) => {
                    last = Some(t);
                    d.key(left(e.i(8)), t, touch(0.15 / d.beat, 0.55, -6.0))?;
                    d.fx(noises::felt(0.1, seed_at(e.t)), t, 1.0, 0.0);
                }
                // (its foot on somebody's head, over the note it plays there)
                "head" => d.fx(noises::bonk(HEADS[e.i(8).clamp(0, 9) as usize % 3]), t, 1.6, 0.0),
                "sour" => d.fx(noises::felt(1.0, seed_at(e.t)), t, 2.3, 0.0),
                "ropes" => d.fx(noises::ropes(seed_at(e.t)), e.t, 1.5, (e.f(5) / 3.5).clamp(-0.6, 0.6)),
                _ => {}
            },
            _ => special(&mut d, &deeds, n, t)?,
        }
    }
    Ok(())
}

/// Deed `n`, at `t` on the song's sixteenths, if it is one of a special's.
fn special(d: &mut Desk, deeds: &[&Event], n: usize, t: f64) -> Played {
    let e = deeds[n];
    let beat = d.beat;
    match e.kind.as_str() {
        // CHOPSTICKS
        "pnc_tap" => {
            for m in [e.i(4), e.i(5)] {
                d.key(m as i32, t, touch(0.3, 0.7, -3.0))?;
            }
        }
        "pnc_dunk" => d.fx(noises::floor(0.35, seed_at(e.t)), t, 2.4, 0.0),
        "pnc_slip" => d.fx(noises::squeak(), e.t, 0.6, 0.0),
        "pnc_clap" => d.fx(noises::clack(), t, 2.8, 0.0),
        "pnc_flick" => d.fx(synth::whoosh(0.34, 350.0, 4200.0, false, 430), t, 1.5, 0.0),
        // INSIDE JOB
        "pnj_start" => {
            // it rolls until its lid claps, and after a clap at nobody on to the next
            let end = next(deeds, &["pnj_end"], e.t).unwrap_or(d.over).min(d.over);
            let mut from = e.t;
            for c in deeds[n..].iter().filter(|c| c.kind == "pnj_clap" && c.t <= end) {
                d.fx(noises::castors(c.t - from), from, 1.0, 0.0);
                from = c.t + 0.3 * beat;
            }
        }
        "pnj_open" => d.key(PICKUP[0], d.ctx.q16(e.f(3) - 0.5 * beat), touch(0.4, 0.75, 0.0))?,
        "pnj_clap" => {
            d.fx(noises::lid(1.0, 431), t, 2.7, 0.0);
            d.key(PICKUP[1], t, touch(0.4, 0.75, 0.0))?;
        }
        "pnj_key" => {
            let i = e.i(3);
            // the last one is left alone in there, if there is time
            let long = if i == 5 && short(deeds, n) {
                0.5
            } else {
                RAG[i.clamp(0, 5) as usize]
            };
            d.key(e.i(4) as i32, t, touch(long, 0.75, 0.0))?;
            let end = next(deeds, &["pnj_pop", "pnj_small", "pnj_end"], e.t).unwrap_or(f64::MAX);
            for (_, b, notes) in RAG_LEFT.iter().filter(|l| l.0 == i) {
                let at = d.ctx.q16(e.t + b * beat);
                if at < end {
                    for m in *notes {
                        d.key(*m, at, touch(0.4, 0.55, -7.0))?;
                    }
                }
            }
        }
        "pnj_knock" => d.fx(noises::inside(), t, 1.7, 0.0),
        "pnj_shiver" => d.key(e.i(4) as i32, t, touch(0.5, 0.75, 0.0))?,
        "pnj_pop" => {
            for m in RAG_END {
                d.key(m, t, touch(1.5, 0.95, -1.0).rings())?;
            }
            d.fx(noises::lid(1.0, 432), t, 2.8, 0.0);
        }
        // RIGHT NOTE
        "pnr_thrown" => {
            d.fx(noises::felt(0.7, 433), t, 1.5, 0.0);
            let up = (e.f(5) - e.t).clamp(0.2, 0.8);
            d.fx(synth::whoosh(up, 300.0, 2600.0, true, 434), e.t, 0.7, 0.0);
        }
        "pnr_sit" => d.fx(noises::floor(0.3, 435), e.t, 1.0, 0.0),
        "pnr_shut" => d.fx(noises::lid(0.0, 436), t, 0.5, 0.0),
        "pnr_tick" => d.fx(noises::tick(), t, 0.5, 0.0),
        "pn_a" => the_low(d, deeds, n, t, false)?,
        "pnr_land" => d.fx(noises::floor(1.0, 437), e.t, 1.7, 0.0),
        "pnr_plank" => {
            let at = d.ctx.q16(e.f(6));
            // (the two it is about are long)
            let long = if e.i(8) == 1 { 1.4 } else { 0.5 };
            let pan = ((e.f(4) - e.f(5)) / 5.0).clamp(-0.5, 0.5);
            d.key(
                e.i(7) as i32,
                at,
                Touch {
                    pan,
                    ..touch(long, 0.7, 1.0).rings()
                },
            )?;
            d.fx(noises::plank(440 + e.i(3) as u64), at, 0.8, pan);
        }
        _ => {}
    }
    Ok(())
}

/// The A at `t`, in all its octaves, and what is wired to it.
fn the_a(d: &mut Desk, t: f64) -> Played {
    d.fx(noises::bang(1.0, 11), t, 1.5, 0.0);
    home(d, t)
}

fn home(d: &mut Desk, t: f64) -> Played {
    for (m, db) in HOME {
        d.key(m, t, touch(2.0, 0.95, db).rings())?;
    }
    Ok(())
}

/// RIGHT NOTE's A, deed `n` at `t`, and how the piece goes on; `again`: only what is not to be heard of it.
fn the_low(d: &mut Desk, deeds: &[&Event], n: usize, t: f64, again: bool) -> Played {
    let end = next(deeds, &["pnr_end"], deeds[n].t).unwrap_or(f64::MAX);
    let mut on: Vec<(f64, i32)> = ON
        .iter()
        .map(|(b, m)| (d.ctx.q16(deeds[n].t + b * d.beat), *m))
        .filter(|o| o.0 < end)
        .collect();
    let gone = |d: &Desk, bus: &str, t: f64| {
        let [a, z] = [0.02, 0.08].map(|s| ((t + s) * SRF) as usize);
        let x = d.mix.bus(bus).and_then(|x| x.get(a..z)).unwrap_or(&[]);
        x.iter().flatten().all(|v| v.abs() < 0.01)
    };
    if again {
        on.retain(|o| gone(d, &d.bus, o.0));
        match (gone(d, &d.bus, t), gone(d, "fx", t)) {
            (true, true) => the_a(d, t)?,
            (true, false) => home(d, t)?,
            _ => {}
        }
    } else {
        the_a(d, t)?;
    }
    for (at, m) in on {
        d.key(m, at, touch(0.5, 0.5, -5.0).rings())?;
    }
    Ok(())
}

/// The enemy can make everybody stop as well, and its silence may fall on the A, which is the one note it can't have: what
/// was cut is played again, when all the fight is there.
fn all_the_same(ctx: &MusicCtx, mix: &mut Mix, k: usize, bus: &str) -> Played {
    let deeds = deeds(ctx, k);
    let mut d = Desk::new(ctx, mix, bus);
    d.over = ctx.show.t_ko;
    match deeds.iter().position(|e| e.kind == "pn_a") {
        Some(n) => the_low(&mut d, &deeds, n, ctx.q16(deeds[n].t), true),
        None => Ok(()),
    }
}
