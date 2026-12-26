//! The part of the BARITONE HORN's second form, THE TOREADOR (design `docs/studio/2026-12-23-baritone-horn-rework-design.md`):
//! OLÉ! ([`passes`]), POINT TAKEN, LOVE AT FIRST SIGHT and THE ROSE ([`scenes`]).
//!
//! **One bar, one pass.** From LOCK the horn plays one bar of the refrain ([`tune`]) and stops one note short; the enemy's crash
//! is that note, on the enemy's own instrument. For that the fight's music goes down to a third from LOCK and is gone for the
//! quarter of a beat of the crash ([`Dip`]). Before LOCK whatever the enemy does is off the beat; only the crash drags it into
//! the horn's time. The home note is played by nobody until the K.O., and then by both, with a major chord.
//!
//! The part is first written ([`Plan`]): a list of cues, each with where it stops when the fight breaks a move off, and the
//! dips. Then it is played, after everything else in the fight is in the mix ([`Sound::give_way`]), so that the dips are under
//! it and never on it. Nothing here reads anything but the recorded events and the fight's key.

use std::collections::BTreeMap;

use bf_core::event::Event;
use bf_core::py::{round_half_even, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::player::loudest;
use bf_sound::music::{MusicCtx, MusicError, Thinner};
use bf_sound::synth;
use bf_sound::traits::{Played, Sound};
use bf_sound::voice::engine2::play::{Bend, Mute, Play, Swell, Technique};
use bf_sound::voice::engine2::{self, Instrument};

use super::super::voice::Art;
use super::BaritoneHornSound;
use crate::composed_parts::UNPITCHED;

#[path = "sound_form2/crowd.rs"]
mod crowd;
#[path = "sound_form2/foley.rs"]
mod foley;
#[path = "sound_form2/passes.rs"]
mod passes;
#[path = "sound_form2/scenes.rs"]
mod scenes;
#[cfg(test)]
#[path = "sound_form2/tests.rs"]
mod tests;
#[path = "sound_form2/tools.rs"]
mod tools;
#[path = "sound_form2/tune.rs"]
mod tune;

use crowd::Wide;
use tune::{Key, into};

/// How loud a note is on its bus over its loudest stretch of [`EAR`] seconds: 1 as a gain (a written tune's note is as loud).
const NOTE: f64 = 0.062;
const EAR: f64 = 0.15;
/// The most a note may peak at on its bus.
const PEAK: f64 = 0.8;
/// Two times this close are the same moment (the show's K.O. is a hair before the hit's).
const SAME: f64 = 0.03;
/// What is left of the fight's music under the refrain; and of the enemy's own line, which would drown the note it owes.
const THIRD: f64 = 0.33;
const FOE: f64 = 0.10;
/// How much of a beat is the crash's alone.
const ALONE: f64 = 0.25;
/// What the picture does after he has won (`form2/finale.rs`): so many roses fall, from when after the K.O., how far apart; and
/// when the bull has lain down beside him.
const ROSES: u32 = 18;
const ROSES_FROM: f64 = 1.5 + 0.35;
const ROSES_EACH: f64 = 0.17;
const LIES: f64 = 3.3;

/// Who a dip is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Who {
    /// The theme's band.
    Band,
    /// The enemy's own bus, and his.
    Foe,
    Own,
    /// The effects both fighters share.
    Fx,
}

/// Somebody gives way from `a` to `z`, down to `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dip {
    who: Who,
    a: f64,
    z: f64,
    to: f64,
    /// How long going takes, and coming back, in seconds.
    go: f64,
    back: f64,
}

impl Dip {
    fn gain(&self, t: f64) -> f64 {
        let down = tools::ease((t - self.a) / self.go.max(1e-6));
        let up = tools::ease((t - self.z) / self.back.max(1e-6));
        1.0 - (1.0 - self.to) * (down - up).max(0.0)
    }
}

/// Who sounds a cue.
#[derive(Clone, Debug)]
enum By {
    /// His own horn.
    Horn(Play),
    /// Somebody of his band.
    Band(&'static Instrument, Play),
    /// The enemy, on its own instrument; heard through what lies on it, up to so many Hz.
    Foe(Play, f64),
    /// A thing, a crowd.
    Thing(Vec<f64>),
    Stands(Wide),
}

/// One sound of the part.
#[derive(Clone, Debug)]
struct Cue {
    /// What it is, for the tests.
    #[cfg_attr(not(test), allow(dead_code))]
    what: &'static str,
    t: f64,
    by: By,
    gain: f64,
    pan: f64,
    /// Where it stops if it still sounds (a blow rings on: never).
    stop: f64,
}

/// What the part reads of the fight.
#[derive(Clone, Copy, Debug)]
struct Facts {
    key: Key,
    /// A beat, and when the fight is over, and whether he won it.
    q: f64,
    t_ko: f64,
    won: bool,
    /// The lowest and the highest note of the enemy's instrument.
    foe: (i32, i32),
    /// It is a drum and the like: its long note is a roll, which is all noise.
    drum: bool,
    /// His side.
    pan: f64,
}

impl Facts {
    /// How loud the enemy's notes are, as a gain: a roll goes through everything.
    fn foe_gain(&self) -> f64 {
        if self.drum { 0.5 } else { 1.0 }
    }
}

/// The part as it is written.
struct Plan {
    f: Facts,
    cues: Vec<Cue>,
    dips: Vec<Dip>,
    /// What is being written stops here: where the fight broke it off.
    stop: f64,
    /// Which bar of the refrain is owed.
    bar: usize,
}

/// Field `i` of an event as a number, counted as the engine counts them (0 the time, 2 whose it is); 0 if there is none.
fn num(e: &Event, i: usize) -> f64 {
    use bf_core::event::Value;
    match i.checked_sub(2).and_then(|j| e.fields.get(j)) {
        Some(Value::Float(x)) if x.is_finite() => *x,
        Some(Value::Int(n)) => *n as f64,
        _ => 0.0,
    }
}

fn whole(e: &Event, i: usize) -> i64 {
    num(e, i) as i64
}

/// A seed from a time, so that two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (t.clamp(0.0, 1e4) * 1000.0) as u64 % 9973
}

fn plain(m: i32, dur: f64, vel: f64) -> Play {
    Play::plain(f64::from(m), dur.max(0.05), vel)
}

/// A note marked with the tongue, as the refrain wants every one of them.
fn marked(m: i32, dur: f64, vel: f64) -> Play {
    Play {
        accent: 0.45,
        ..plain(m, dur, vel)
    }
}

/// A note stopped by the tongue.
fn short(m: i32, dur: f64, vel: f64) -> Play {
    Play {
        accent: 0.3,
        mute: Mute::Choked,
        ..plain(m, dur, vel)
    }
}

fn slide(cents: f64, at: f64, over: f64) -> Option<Bend> {
    Some(Bend {
        cents,
        at: at.max(0.0),
        over: over.max(0.01),
    })
}

fn swell(from: f64, to: f64, over: f64) -> Option<Swell> {
    Some(Swell { from, to, over })
}

impl Plan {
    fn new(f: Facts) -> Plan {
        Plan {
            f,
            cues: Vec::new(),
            dips: Vec::new(),
            stop: f64::INFINITY,
            bar: 0,
        }
    }

    /// Writes a cue down, if the move is still on then and the fight too.
    fn cue(&mut self, what: &'static str, t: f64, by: By, gain: f64, pan: f64) {
        if t < self.stop - 1e-6 && t <= self.f.t_ko + SAME && t >= 0.0 {
            self.cues.push(Cue {
                what,
                t,
                by,
                gain,
                pan,
                stop: self.stop.min(self.f.t_ko),
            });
        }
    }

    /// The last cue is a blow: whatever comes, it rings out.
    fn rings(&mut self) {
        if let Some(c) = self.cues.last_mut() {
            c.stop = f64::INFINITY;
        }
    }

    fn horn(&mut self, what: &'static str, t: f64, play: Play, gain: f64) {
        self.cue(what, t, By::Horn(play), gain, self.f.pan);
    }

    fn band(&mut self, what: &'static str, t: f64, who: &'static Instrument, play: Play, gain: f64, pan: f64) {
        self.cue(what, t, By::Band(who, play), gain, pan);
    }

    fn foe(&mut self, what: &'static str, t: f64, play: Play, gain: f64) {
        self.cue(what, t, By::Foe(play, f64::INFINITY), gain, -self.f.pan);
    }

    fn thing(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64) {
        self.cue(what, t, By::Thing(x), gain, 0.0);
    }

    /// A thing that is on the enemy's side of the picture.
    fn its(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64) {
        self.cue(what, t, By::Thing(x), gain, -self.f.pan);
    }

    fn stands(&mut self, what: &'static str, t: f64, x: Wide, gain: f64) {
        self.cue(what, t, By::Stands(x), gain, 0.0);
    }

    /// `who` gives way.
    fn dip(&mut self, who: Who, (a, z): (f64, f64), to: f64, (go, back): (f64, f64)) {
        let z = z.min(self.stop).min(self.f.t_ko);
        if z > a {
            self.dips.push(Dip {
                who,
                a,
                z,
                to,
                go,
                back,
            });
        }
    }

    /// Everybody but him gives way.
    fn hush(&mut self, span: (f64, f64), to: f64, ways: (f64, f64)) {
        for who in [Who::Band, Who::Foe, Who::Own, Who::Fx] {
            self.dip(who, span, to, ways);
        }
    }

    /// The note `m` where the enemy's instrument sings: near the middle of what it has, and rather over the horn than under it.
    fn for_foe(&self, m: i32) -> i32 {
        let (lo, hi) = self.f.foe;
        let far = |v: i32| {
            let out = (lo - v).max(0) + (v - hi).max(0);
            (
                40 * out + 2 * (v - (lo + hi) / 2).abs() + (v - m).abs() + if v < m { 6 } else { 0 },
                v,
            )
        };
        (-4..=4).map(|k| m + 12 * k).min_by_key(|&v| far(v)).unwrap_or(m)
    }

    /// Whether the blow at `t` is the one that ends the fight for him.
    fn last_blow(&self, t: f64) -> bool {
        self.f.won && (t - self.f.t_ko).abs() < SAME
    }

    /// The missing note: at `t` the enemy pays step `s` of `key` with its head, `big` hard, for `secs`. For the quarter of a
    /// beat it has the whole world to itself. (The blow that ends the fight owes nothing: home is [`home`]'s.)
    fn owed(&mut self, t: f64, key: Key, s: i32, secs: f64, big: f64) {
        let last = self.last_blow(t);
        self.hush((t - 0.012, t + ALONE * self.f.q), 0.0, (0.012, 0.12));
        let m = key.at(if last { 1 } else { s });
        if !last {
            let play = Play {
                accent: 0.8,
                ..plain(self.for_foe(m), if self.f.drum { 0.6 * secs } else { secs }, 0.95)
            };
            self.foe("owed", t, play, self.f.foe_gain() * (1.7 + 0.5 * big));
            self.rings();
            // (one instrument, one note: what it was playing waits for the next beat)
            self.dip(Who::Foe, (t, t + 0.75 * self.f.q), 0.0, (0.012, 0.1));
        }
        self.its("blow", t, foley::blow(big, seed_at(t)), 0.50 + 0.25 * big);
        self.rings();
        self.its("rope", t + 0.004, foley::rope(f64::from(into(m, (41, 53))), 1.0), 0.32);
        self.rings();
    }
}

/// The whole part of the fight, from his events (`mine`, in order, up to the K.O.) and the times the enemy ran into a rope.
fn written(f: Facts, mine: &[&Event], ropes: &[f64]) -> Plan {
    let mut p = Plan::new(f);
    let mut all = passes::read(mine);
    let scenes = scenes::read(mine);
    // (the refrain goes on where it stopped, whichever move had the last of it)
    let (mut i, mut j) = (0, 0);
    while i < all.len() || j < scenes.len() {
        let pass = all.get(i).map_or(f64::INFINITY, passes::Pass::from);
        if scenes.get(j).is_some_and(|s| s.t0 <= pass) {
            scenes::play(&mut p, &scenes[j]);
            j += 1;
        } else {
            let next = all.get(i + 1).map_or(f64::INFINITY, passes::Pass::from);
            passes::play(&mut p, &mut all[i], next);
            i += 1;
        }
    }
    p.stop = f64::INFINITY;
    passes::between(&mut p, mine, ropes);
    p
}

/// Home at last, at `t`, the blow that ends it: the root and the fifth from everybody, and when that has rung a while the major
/// third, whatever the fight's mode was. It is over by `end`.
fn home(p: &mut Plan, t: f64, end: f64) {
    let (key, q) = (p.f.key.major(), p.f.q);
    let long = (end - t).max(0.3);
    let third = if long > 2.4 * q { q } else { 0.5 * q };
    let dying = |m: i32, secs: f64, vel: f64| Play {
        accent: 0.6,
        swell: swell(1.0, 0.45, secs),
        ..plain(m, secs, vel)
    };
    let its = if p.f.drum { long.min(0.8 * q) } else { long };
    p.foe("home", t, dying(p.for_foe(key.at(1)), its, 0.95), 1.9 * p.f.foe_gain());
    p.rings();
    let low = key.home_from(36);
    p.band("home", t, &TUBA, dying(low, long, 0.9), 1.3, 0.0);
    p.rings();
    p.horn("home", t, dying(key.at(1), long, 0.95), 1.5);
    p.rings();
    p.band("home", t, &HORN, dying(key.at(5), long, 0.85), 0.9, -p.f.pan);
    p.rings();
    let rest = long - third;
    for (who, m, g) in [(&HORN, key.at(3), 1.1), (&TRUMPET, key.at(10), 0.7)] {
        let play = Play {
            technique: Technique::SoftTongue,
            swell: swell(0.45, 0.8, 0.5 * rest),
            ..plain(m, rest, 0.8)
        };
        p.band("major", t + third, who, play, g, 0.0);
        p.rings();
    }
}

/// His band: more of his own kind, and the brass that marches behind a bullfighter.
use super::super::voice::ENGINE2 as HORN;
use crate::fighters::trumpet::voice::ENGINE2 as TRUMPET;
use crate::fighters::tuba::voice::ENGINE2 as TUBA;

/// The kit's articulation nearest to `play` (the Classic arrangement has the horn's own synth and no more).
fn kit_art(play: &Play) -> Art {
    match play {
        p if p.mute == Mute::Choked => Art::STACCATO,
        p if p.mute != Mute::Open => Art::MUTED,
        p if p.technique == Technique::Flutter => Art::FLUTTER,
        p if p.bend.is_some_and(|b| b.cents < -150.0) => Art::FALL,
        p if p.scoop.is_some_and(|b| b.cents < -250.0) => Art::RIP,
        p if p.accent > 0.0 => Art::ACCENT,
        _ => Art::LEGATO,
    }
}

impl BaritoneHornSound {
    /// Whether this fight has the second form.
    pub(super) fn is_form2(&self, ctx: &MusicCtx) -> bool {
        let own = |e: &Event| e.kind == "bh_pose" && e.who() == Some(self.k);
        ctx.rec.events.iter().any(own)
    }

    fn facts(&self, ctx: &MusicCtx) -> Facts {
        Facts {
            key: Key::of(&ctx.harmony),
            q: ctx.show.grid.beat,
            t_ko: ctx.show.t_ko,
            won: ctx.show.win == self.k,
            foe: ctx.voices[self.enemy()].register(),
            drum: UNPITCHED.contains(&ctx.cfg[self.enemy()].pp.as_str()),
            pan: self.pan(),
        }
    }

    /// The part of the fight, written.
    fn form2_plan(&self, ctx: &MusicCtx) -> Plan {
        let on = || ctx.rec.events.iter().take_while(|e| e.t <= ctx.show.t_ko + SAME);
        let mine: Vec<&Event> = on()
            .filter(|e| e.who() == Some(self.k) && e.kind.starts_with("bh"))
            .collect();
        let foe = self.enemy();
        let ropes: Vec<f64> = on()
            .filter(|e| e.kind == "rope" && e.who() == Some(foe))
            .map(|e| e.t)
            .collect();
        written(self.facts(ctx), &mine, &ropes)
    }

    /// Between its moves: its line, held softly on every other beat, thinner as it loses, where the composer wrote it no part.
    /// (Its moves are played later, over everything: [`BaritoneHornSound::form2_fight`].)
    pub(super) fn form2_line(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        if ctx.writes(self.name(ctx)) {
            return Ok(());
        }
        let (s16, bus) = (ctx.show.grid.s16, self.bus(ctx));
        let mut thin = Thinner::new(3.0);
        let mut slot = round_half_even(ctx.q16(ctx.show.grid.t_fight) / s16);
        while slot * s16 < ctx.show.t_ko {
            let t = slot * s16;
            if thin.keep(slot, ctx.hp_at(self.k, t) / 100.0) {
                let x = self.horn(ctx, self.sounded(ctx, t)?, 7.0, 0.7)?;
                let (x, g, _) = self.colour(ctx, &x, t, 1.0, &self.colour_args())?;
                mix.note(
                    &bus,
                    &Sig::Mono(x),
                    t,
                    0.20 * g,
                    self.pan(),
                    ctx.one_voice(self.name(ctx)),
                );
            }
            slot += 8.0;
        }
        Ok(())
    }

    /// The fight's part (from [`Sound::give_way`]): everybody gives way, and then it plays.
    pub(super) fn form2_fight(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let p = self.form2_plan(ctx);
        let (own, foe) = (self.bus(ctx), ctx.bus_of(&ctx.show.names[self.enemy()]));
        let names: Vec<String> = mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        for name in &names {
            let who = match name.as_str() {
                n if n == own => Who::Own,
                n if n == foe => Who::Foe,
                "fx" => Who::Fx,
                _ => Who::Band,
            };
            give(mix.gives_way(name), &p.dips, who);
        }
        self.form2_sound(ctx, mix, &p.cues, &own)
    }

    /// Puts `cues` into the mix: his notes and his band's on the bus `own`.
    fn form2_sound(&self, ctx: &MusicCtx, mix: &mut Mix, cues: &[Cue], own: &str) -> Played {
        // (a bar comes round again and again: what his band has played once it plays the same)
        let mut kept: BTreeMap<String, Vec<f64>> = BTreeMap::new();
        // (the Classic arrangement is a smaller band: things are as much smaller)
        let things = if ctx.engine2_of(super::H).is_none() { 0.72 } else { 1.0 };
        for c in cues {
            let (x, bus) = match &c.by {
                By::Stands(x) => {
                    let mut x = x.clone();
                    x.iter_mut().flatten().for_each(|v| *v *= things * c.gain);
                    mix.place("fx", &Sig::Stereo(cut_wide(x, c.stop - c.t)), c.t, 1.0, 0.0);
                    continue;
                }
                By::Thing(x) => {
                    let x = tools::upto(x.clone(), c.stop - c.t, 0.03);
                    mix.place("fx", &Sig::Mono(x), c.t, things * c.gain, c.pan);
                    continue;
                }
                By::Horn(play) => (self.form2_horn(ctx, play)?, own.to_string()),
                By::Band(who, play) => {
                    let play = tidy(play);
                    let key = format!("{} {:?}", who.name, play);
                    let x = kept
                        .entry(key)
                        .or_insert_with(|| engine2::play(who, &play, round_nd(play.dur + 0.2, 2), 0));
                    (x.clone(), own.to_string())
                }
                By::Foe(play, through) => {
                    let play = tidy(play);
                    let pp = &ctx.cfg[self.enemy()].pp;
                    let x = ctx.note_played(pp, &play, round_nd(play.dur + 0.35, 2))?.to_vec();
                    let x = if through.is_finite() {
                        synth::lp(&x, *through, 2)
                    } else {
                        x
                    };
                    (x, ctx.bus_of(&ctx.show.names[self.enemy()]))
                }
            };
            let loud = loudest(&x, EAR);
            if loud < 1e-9 {
                continue;
            }
            // (a drum's voice is all blow: as loud as a singer's it would be a cannon)
            let sings = match c.by {
                By::Foe(..) => (loudest(&x, 0.3) / loudest(&x, 0.05).max(1e-9)).clamp(0.35, 1.0),
                _ => 1.0,
            };
            let peak = x.iter().fold(1e-9f64, |m, v| m.max(v.abs()));
            let g = (c.gain * NOTE / loud).min(PEAK / peak) * sings;
            let x = tools::upto(x, c.stop - c.t, 0.03);
            mix.place(&bus, &Sig::Mono(x), c.t, g, c.pan);
        }
        Ok(())
    }

    /// `play` on his own horn: the built one, or under Classic the kit's.
    fn form2_horn(&self, ctx: &MusicCtx, play: &Play) -> Result<Vec<f64>, MusicError> {
        let play = tidy(play);
        if ctx.engine2_of(super::H).is_none() {
            return Ok(Self::kit_secs(play.midi as i32, play.dur, play.vel, &kit_art(&play)));
        }
        let x = ctx.note_played(super::H, &play, round_nd(play.dur + 0.16, 2))?;
        Ok(x.to_vec())
    }

    /// A few sounds outside the fight, on the bus `bus`.
    fn form2_outside(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str, write: impl FnOnce(&mut Plan)) -> Played {
        let mut p = Plan::new(Facts {
            t_ko: f64::INFINITY,
            ..self.facts(ctx)
        });
        write(&mut p);
        self.form2_sound(ctx, mix, &p.cues, bus)
    }

    /// Its name on the card: a roll of the valves, three times the 5, and the third over it. No home: that is a promise.
    pub(super) fn form2_title(&self, ctx: &MusicCtx, mix: &mut Mix, t: f64) -> Played {
        let (s16, bus) = (ctx.show.grid.s16, self.bus(ctx));
        // (a frame late: the video loops from a quiet end to here)
        let t = t + 0.03;
        self.form2_outside(ctx, mix, &bus, |p| {
            let key = p.f.key;
            p.thing("roll", t, foley::castanets(5, 0.9 * s16, 3), 0.16);
            for (j, g) in [(0.0, 1.1), (2.0, 0.9), (3.0, 1.0)] {
                p.horn("title", t + j * s16, short(key.at(5), 0.8 * s16, 0.9), g);
                p.thing("title", t + j * s16, foley::castanet(j < 1.0, 5), 0.16);
            }
            let held = t + 4.0 * s16;
            p.horn("title", held, marked(key.at(5), 3.4 * s16, 1.0), 1.2);
            p.band("title", held, &HORN, marked(key.at(3), 3.4 * s16, 0.95), 1.0, 0.0);
            p.thing("title", held, foley::castanet(false, 6), 0.2);
        })
    }

    /// The count, on castanets, and over it the first bar of the refrain, a note a word: 5, 6, 5. On FIGHT! there is a note
    /// missing.
    pub(super) fn form2_count(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let (grid, bus) = (ctx.show.grid.clone(), self.bus(ctx));
        self.form2_outside(ctx, mix, &bus, |p| {
            let key = p.f.key;
            for (j, (t, _)) in grid.count.iter().take(3).enumerate() {
                for (b, high, g) in [(0.0, false, 0.2), (0.5, true, 0.12), (0.75, true, 0.14)] {
                    p.thing("count", t + b * grid.beat, foley::castanet(high, 7 + j as u64), g);
                }
                let step = [5, 6, 5][j];
                p.horn("count", *t, marked(key.at(step), 0.8 * grid.beat, 0.8), 0.9);
            }
        })
    }

    /// It lost: the horn goes over with all its valves, and a music box somewhere plays 5, 6, 5 and no more.
    pub(super) fn form2_fall(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let (t, q, bus) = (ctx.show.t_hs, ctx.show.grid.beat, self.bus(ctx));
        self.form2_outside(ctx, mix, &bus, |p| {
            let key = p.f.key;
            let droop = Play {
                technique: Technique::HalfValve,
                bend: slide(-1100.0, 0.08, 0.5),
                swell: swell(1.0, 0.2, 0.6),
                ..plain(key.at(5), 0.62, 0.85)
            };
            p.horn("falls", t, droop, 1.0);
            p.thing("falls", t + 0.05, foley::clatter(8, 0.6, 820.0, true, 41), 0.22);
            p.stands("falls", t + 0.1, crowd::ooh(16, 1.0, 43), 0.2);
            for (b, s) in [(1.0, 5), (2.0, 6), (2.75, 5)] {
                let m = f64::from(key.major().at(s) + 24);
                p.thing("music box", t + b * q, foley::tine(m, 1.2), 0.13);
            }
        })
    }

    /// It won: home at the K.O. ([`home`]), and on "WINS" a short quiet cadence, 5 and home, bare: the band has its own third
    /// there. Far off somebody content says so.
    pub(super) fn form2_wins(&self, ctx: &MusicCtx, mix: &mut Mix, tw: f64) -> Played {
        let (t_ko, q, bus) = (ctx.show.t_ko, ctx.show.grid.beat, self.bus(ctx));
        // (the band comes in again on the next bar, in the fight's own mode)
        let next = ctx.show.grid.next_bar(t_ko + 0.02);
        let end = if next > t_ko + 0.45 { next.min(tw) } else { tw } - 0.06;
        self.form2_outside(ctx, mix, &bus, |p| {
            p.f.won = true;
            home(p, t_ko, end);
        })?;
        let over = ctx.show.t_solo - 0.05;
        self.form2_outside(ctx, mix, "solo", |p| {
            p.stop = over;
            p.f.pan = 0.0;
            let key = p.f.key;
            let soft = |m: i32, secs: f64| Play {
                technique: Technique::SoftTongue,
                ..plain(m, secs, 0.55)
            };
            for (b, m, under, long) in [
                (0.0, key.at(5), key.at(-2), 0.7),
                (0.75, key.at(5), key.at(-2), 0.22),
                (1.0, key.at(1), key.at(-2), 1.8),
            ] {
                p.horn("cadence", tw + b * q, soft(m, long * q), 0.8);
                p.band("cadence", tw + b * q, &HORN, soft(under, long * q), 0.55, 0.0);
            }
            p.thing("cadence", tw + 1.0 * q, foley::castanet(false, 11), 0.08);
            // (the picture's: the stands throw roses, and the bull comes back and lies down beside him)
            for j in 0..ROSES {
                let t = t_ko + ROSES_FROM + ROSES_EACH * f64::from(j);
                p.thing("rose", t, foley::rustle(0.12, 19 + u64::from(j)), 0.02);
            }
            let m = f64::from(into(key.at(5), (41, 52)));
            p.thing("content", t_ko + LIES, foley::moo(m, 1.0, 13), 0.12);
        })
    }

    /// It is put together again: the three tones of the chord, slurred, a valve pressed home for each.
    pub(super) fn form2_whole(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let t = ctx.q16(ctx.show.grid.t_reassemble);
        let s16 = ctx.show.grid.s16;
        let tones = self.triad(ctx, t)?;
        self.form2_outside(ctx, mix, "solo", |p| {
            p.f.pan = 0.0;
            for (j, m) in tones.into_iter().enumerate() {
                let at = t + j as f64 * s16;
                let play = Play {
                    technique: Technique::SoftTongue,
                    ..plain(m + 12, 2.6 * s16, 0.6)
                };
                p.horn("whole", at, play, 0.6);
                p.thing("whole", at, foley::castanet(j == 1, 17 + j as u64), 0.07);
            }
        })
    }
}

/// A note as the voices keep them: its times to a hundredth of a second, its strength to a hundredth.
fn tidy(play: &Play) -> Play {
    Play {
        dur: round_nd(play.dur.max(0.05), 2),
        vel: round_nd(play.vel.clamp(0.0, 1.0), 2),
        ..play.clone()
    }
}

/// `x` up to `secs`, going out over 30 ms there.
fn cut_wide(mut x: Wide, secs: f64) -> Wide {
    let n = (secs.clamp(0.0, 60.0) * SRF) as usize;
    if n < x.len() {
        x.truncate(n);
        for (j, v) in x.iter_mut().enumerate() {
            let g = tools::ease((n - 1 - j) as f64 / SRF / 0.03);
            *v = v.map(|s| s * g);
        }
    }
    x
}

/// The bus `b` gives way through those of `dips` that are `who`'s: where two of them meet, as far down as the deeper one.
fn give(b: &mut [[f64; 2]], dips: &[Dip], who: Who) {
    let own: Vec<&Dip> = dips.iter().filter(|d| d.who == who).collect();
    if own.is_empty() {
        return;
    }
    let mut gain = vec![1.0f32; b.len()];
    for d in own {
        let from = (d.a.max(0.0) * SRF) as usize;
        let to = (((d.z + d.back).max(0.0) * SRF) as usize + 1).min(b.len());
        for (i, g) in gain.iter_mut().enumerate().take(to).skip(from) {
            *g = g.min(d.gain(i as f64 / SRF) as f32);
        }
    }
    for (s, g) in b.iter_mut().zip(&gain) {
        *s = s.map(|v| v * f64::from(*g));
    }
}
