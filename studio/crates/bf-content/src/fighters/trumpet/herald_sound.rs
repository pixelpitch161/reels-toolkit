//! The second form's part in the score: THE ROYAL TREATMENT (`bf_sim::brain::trumpet`). A herald has one instrument, and
//! everything it does is announced on it.
//!
//! **One tune for the whole fight** ([`tune`]): the prelude of Charpentier's *Te Deum*, three notes a phrase. The two small
//! gloves are its first two, ta, ta; the big one is the third, TAAA, and only a TAAA that lands takes the tune on. One that
//! misses is a "pfff", and the same bite is tried again. While the herald bows over its carpet it plays the last bite over
//! to itself, far away, so the next one goes on from there.
//!
//! **RED CARPET** ([`carpet`]): felt and dust under it. THUMP, a slap, a roll that rumbles until it finds somebody, a fat thud.
//!
//! **KNIGHTY KNIGHT, GUARD OF HONOR, IF THE CROWN FITS** ([`ceremonies`]): two tings and a sword that sways on one low note; a
//! beat of nothing; BONK. Three pairs of boots, one voice more with each, a chord. The floor itself, a bell, one long
//! shining chord, and the last three notes of the tune as hammer blows, with a rest before the last.
//!
//! **The ends** ([`ends`], on the picture's own clock, [`super::when`]): the king's slippers; or two cracked notes, and the
//! winner plays the third.
//!
//! The part is written down first ([`Plan`]): cues, each with where it stops when something breaks its move off, and the
//! places where the band gives way ([`Dip`]). It is played when everything else of the fight is in the mix
//! ([`HeraldPart::give_way`]), so that a silence never swallows the blow after it.

use bf_core::event::{Event, Value};
use bf_core::harmony::{Harmony, HarmonyError};
use bf_core::py::{py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::player::{TUNE_GAIN, sounded};
use bf_sound::music::{self, MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::Played;
use bf_sound::voice::engine2::play::{Bend, Mute, Play, Swell, Technique, Vibrato};

use super::when::When;

mod carpet;
mod ceremonies;
mod ends;
mod foley;
#[cfg(test)]
mod tests;
mod tune;

/// The name the part's errors carry.
const H: &str = "TRUMPET";
/// The form this part belongs to.
pub(super) const FORM: i64 = 2;
/// The shortest note its horn can play, in seconds.
const LEAST: f64 = 0.0505;
/// The lowest note it is asked for.
const LOW: i32 = 55;
/// The most of a note that its own bus takes under Composed, in notes of its tune: the mix turns down what stands out of a
/// fighter's own bus, and all that comes after it. The rest goes on the effects' bus.
const OWN: f64 = 1.35;
/// What a note on the effects' bus needs to be as loud there as on its own, under Composed and under Classic.
const LIFT: [f64; 2] = [4.0, 1.3];
/// Classic turns nothing down by itself, and its trumpet is a softer one: how much louder its notes are there, and how much
/// softer all the things.
const CLASSIC: (f64, f64) = (1.6, 0.5);
/// What ends a move, whatever it had going.
const OVER: [&str; 8] = [
    "tp_off",
    "tp_start",
    "tpa_start",
    "tpb_start",
    "tpc_start",
    "tpa_end",
    "tpb_end",
    "tpc_end",
];
/// How fast a sound is stopped that something breaks off, seconds.
const CHOP: f64 = 0.025;
/// How long the band takes to go, and to come back, seconds.
const GOES: f64 = 0.05;
const COMES: f64 = 0.03;

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// Field `i` of an event as a number, counted as the engine counts them (3 is the first one after whose it is); 0 if there
/// is none.
fn num(e: &Event, i: usize) -> f64 {
    match i.checked_sub(2).and_then(|j| e.fields.get(j)) {
        Some(Value::Float(x)) if x.is_finite() => *x,
        Some(Value::Int(n)) => *n as f64,
        _ => 0.0,
    }
}

fn whole(e: &Event, i: usize) -> i64 {
    num(e, i) as i64
}

/// When the first of `later` comes that is one of `kinds`.
fn next(later: &[&Event], kinds: &[&str]) -> Option<f64> {
    later.iter().find(|n| kinds.contains(&n.kind.as_str())).map(|n| n.t)
}

/// Everybody gives way from `a` to `z`: the band and the enemy's notes down to `to`; in a full silence (`hush`) all the
/// rest too.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dip {
    a: f64,
    z: f64,
    to: f64,
    hush: bool,
}

impl Dip {
    /// What is left at `t` of something that goes down to `to`.
    fn gain(&self, t: f64) -> f64 {
        let down = ((t - self.a) / GOES).clamp(0.0, 1.0);
        let up = ((t - self.z + COMES) / COMES).clamp(0.0, 1.0);
        1.0 - (1.0 - self.to) * (down - up).max(0.0)
    }
}

/// What makes a sound.
#[derive(Clone, Debug)]
enum Make {
    /// Its horn. The gain is in notes of its tune: 1 is as loud as one of those.
    Horn(Box<Play>),
    /// The enemy's own instrument, the same way.
    Foe(Box<Play>),
    Thing(Vec<f64>),
}

/// What is done to the pitch of a whole note when it is there.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Warp {
    None,
    /// It sways, down first: how far (half steps), and how often a second.
    Sway(f64, f64),
    /// It is so much too low (half steps).
    Flat(f64),
    /// It sags: how far (half steps), and from when to when (seconds into the note).
    Sags(f64, f64, f64),
}

/// One sound of the part.
#[derive(Clone, Debug)]
struct Cue {
    what: &'static str,
    t: f64,
    make: Make,
    gain: f64,
    pan: f64,
    /// Where it stops if it still sounds (a blow rings on: never).
    stop: f64,
    /// It is meant to be heard in a silence.
    alone: bool,
    warp: Warp,
}

/// The cue just written down, for what is special about it (nothing, if it came after the K.O.).
struct Noted<'a>(Option<&'a mut Cue>);

impl Noted<'_> {
    /// It stops at `t` at the latest.
    fn until(mut self, t: f64) -> Self {
        if let Some(c) = &mut self.0 {
            c.stop = c.stop.min(t);
        }
        self
    }

    /// It sounds alone, in a silence.
    fn alone(mut self) -> Self {
        if let Some(c) = &mut self.0 {
            c.alone = true;
        }
        self
    }

    fn pan(mut self, pan: f64) -> Self {
        if let Some(c) = &mut self.0 {
            c.pan = pan;
        }
        self
    }

    fn warped(mut self, warp: Warp) -> Self {
        if let Some(c) = &mut self.0 {
            c.warp = warp;
        }
        self
    }
}

/// A note of its horn held for `secs`, as hard as `vel`.
fn tone(midi: i32, secs: f64, vel: f64) -> Play {
    Play::plain(f64::from(midi), round_nd(secs.max(LEAST), 3), round_nd(vel, 1))
}

/// The same with a soft tongue, through a cup: from the next room.
fn soft(midi: i32, secs: f64, vel: f64) -> Play {
    Play {
        technique: Technique::SoftTongue,
        mute: Mute::Cup,
        ..tone(midi, secs, vel)
    }
}

fn swell(from: f64, to: f64, over: f64) -> Option<Swell> {
    Some(Swell {
        from,
        to,
        over: round_nd(over.max(0.02), 3),
    })
}

fn slide(cents: f64, at: f64, over: f64) -> Option<Bend> {
    Some(Bend {
        cents,
        at: round_nd(at.max(0.0), 3),
        over: round_nd(over.max(0.02), 3),
    })
}

fn shaking(cents: f64, hz: f64, wait: f64) -> Option<Vibrato> {
    Some(Vibrato { cents, hz, wait })
}

/// The part as it is worked out from the fight's events, before a note of it is played.
struct Plan<'a> {
    harmony: &'a Harmony,
    beat: f64,
    t_ko: f64,
    pan: f64,
    cues: Vec<Cue>,
    dips: Vec<Dip>,
    /// How many bites of the tune have landed.
    bites: usize,
    /// When the phrase that is going on means to strike.
    blows: [f64; 3],
    /// When the move that is going on is over, or broken off: nothing of it begins after that.
    end: f64,
}

impl<'a> Plan<'a> {
    fn new(harmony: &'a Harmony, beat: f64, t_ko: f64, pan: f64) -> Plan<'a> {
        Plan {
            harmony,
            beat,
            t_ko,
            pan,
            cues: Vec::new(),
            dips: Vec::new(),
            bites: 0,
            blows: [0.0; 3],
            end: t_ko,
        }
    }

    fn all(mut self, mine: &[&Event]) -> Result<Self, MusicError> {
        for (i, e) in mine.iter().enumerate() {
            let later = &mine[i + 1..];
            self.end = next(later, &OVER).unwrap_or(self.t_ko).min(self.t_ko);
            match e.kind.as_bytes() {
                [b't', b'p', b'_', ..] => self.carpet(e, later)?,
                [b't', b'p', b'a', ..] => self.knight(e, later)?,
                [b't', b'p', b'b', ..] => self.guard(e, later)?,
                [b't', b'p', b'c', ..] => self.crown(e, later)?,
                _ => {}
            }
        }
        self.hold_still();
        Ok(self)
    }

    /// Whatever still sounds when a silence begins stops there, if it is not meant to be heard in it.
    fn hold_still(&mut self) {
        for d in self.dips.iter().filter(|d| d.hush) {
            for c in self.cues.iter_mut().filter(|c| !c.alone && c.t < d.a) {
                c.stop = c.stop.min(d.a + CHOP);
            }
        }
    }

    /// `t` on the sixteenth it is meant for (an event comes up to a step after its beat), or as it is.
    fn on(&self, t: f64) -> f64 {
        let s16 = 0.25 * self.beat;
        let q = (t / s16).round() * s16;
        if (q - t).abs() < 0.03 { q } else { t }
    }

    fn cue(&mut self, what: &'static str, t: f64, make: Make, gain: f64) -> Noted<'_> {
        if t > self.end + 0.01 || t < 0.0 {
            return Noted(None);
        }
        self.cues.push(Cue {
            what,
            t,
            make,
            gain,
            pan: self.pan,
            stop: f64::INFINITY,
            alone: false,
            warp: Warp::None,
        });
        Noted(self.cues.last_mut())
    }

    /// Its horn.
    fn horn(&mut self, what: &'static str, t: f64, play: Play, gain: f64) -> Noted<'_> {
        self.cue(what, t, Make::Horn(Box::new(play)), gain)
    }

    /// A thing.
    fn thing(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64) -> Noted<'_> {
        self.cue(what, t, Make::Thing(x), gain)
    }

    /// The same for something that goes on and on: it stops with its move, and at `stop`.
    fn bed(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64, stop: f64) -> Noted<'_> {
        let end = stop.min(self.end);
        self.thing(what, t, x, gain).until(end)
    }

    /// A long note of its horn: it stops with its move, and at `stop`.
    fn held(&mut self, what: &'static str, t: f64, play: Play, gain: f64, stop: f64) -> Noted<'_> {
        let end = stop.min(self.end);
        self.horn(what, t, play, gain).until(end)
    }

    /// The band gives way from `a` to `z`, down to `to`.
    fn dip(&mut self, a: f64, z: f64, to: f64) {
        self.gives_way(a, z, to, false);
    }

    /// Nothing at all from `a` to `z`.
    fn hush(&mut self, a: f64, z: f64) {
        self.gives_way(a, z, 0.0, true);
    }

    fn gives_way(&mut self, a: f64, z: f64, to: f64, hush: bool) {
        let z = z.min(self.end);
        if z > a + 0.02 {
            self.dips.push(Dip { a, z, to, hush });
        }
    }

    /// The chord at `t` (a beat worked out here can be a hair before its bar).
    fn chord(&self, t: f64) -> &'a str {
        self.harmony.chord_at(t + 1e-4)
    }

    /// The tone of the chord at `t` nearest to `want`.
    fn near(&self, t: f64, want: i32) -> Result<i32, MusicError> {
        tune::tone(self.harmony, self.chord(t), None, want).map_err(bad)
    }

    /// Its root, its third or its fifth (0, 1, 2) nearest to `want`.
    fn member(&self, t: f64, which: usize, want: i32) -> Result<i32, MusicError> {
        tune::tone(self.harmony, self.chord(t), Some(which), want).map_err(bad)
    }

    /// The next bite of the tune, its small notes at `small` and its TAAA at `last`.
    fn bite(&self, small: [f64; 2], last: f64) -> Result<[i32; 3], MusicError> {
        let under = small.map(|t| self.chord(t));
        tune::fitted(self.harmony, tune::next(self.bites), under, self.chord(last)).map_err(bad)
    }

    /// `n` more voices under `top`, each the next tone of the chord at `t` that is at least a third lower.
    fn under(&self, t: f64, top: i32, n: usize) -> Result<Vec<i32>, MusicError> {
        let tones = self.harmony.chord_tones(LOW, top, self.chord(t)).map_err(bad)?;
        let mut last = top;
        let mut out = Vec::new();
        for m in tones.into_iter().rev() {
            if out.len() < n && last - m >= 3 {
                out.push(m);
                last = m;
            }
        }
        Ok(out)
    }

    /// A chord of trumpets: `play` on `top`, and `n` voices under it.
    fn trumpets(
        &mut self,
        what: &'static str,
        (t, top, n): (f64, i32, usize),
        gain: f64,
        play: impl Fn(i32) -> Play,
    ) -> Result<(), MusicError> {
        let under = self.under(t, top, n)?;
        let together = 1 + under.len() as u8;
        for (j, m) in std::iter::once(top).chain(under).enumerate() {
            let play = Play { together, ..play(m) };
            let wide = [0.0, -0.45, 0.45, -0.2, 0.2][j % 5];
            self.horn(what, t, play, if j == 0 { gain } else { 0.62 * gain })
                .pan(wide)
                .alone();
        }
        Ok(())
    }
}

/// The first `secs` of `x`, going out over [`CHOP`] at their end; all of it if it is not longer.
fn upto(mut x: Vec<f64>, secs: f64) -> Vec<f64> {
    let n = (secs.clamp(0.0, 60.0) * SRF) as usize;
    if n < x.len() {
        x.truncate(n);
        for (i, v) in x.iter_mut().enumerate() {
            *v *= ((n - 1 - i) as f64 / SRF / CHOP).min(1.0);
        }
    }
    x
}

/// Classic's voice has one way to play a note: its slides and its swells are made on the note `x` itself.
fn by_hand(x: Vec<f64>, play: &Play) -> Result<Vec<f64>, MusicError> {
    let mut x = x;
    if let Some(s) = play.scoop {
        x = music::gliss(&x, -s.cents / 100.0, s.at + s.over)?;
    }
    if let Some(b) = play.bend {
        x = music::bend(&x, b.cents / 100.0, b.at, b.at + b.over)?;
    }
    if let Some(s) = play.swell {
        for (i, v) in x.iter_mut().enumerate() {
            *v *= s.from + (s.to - s.from) * (i as f64 / SRF / s.over).min(1.0);
        }
    }
    Ok(x)
}

/// The note `play` of the cue `c` on the instrument `name`: a loud one half on `bus` and half on the effects'.
fn blown(ctx: &MusicCtx, mix: &mut Mix, bus: &str, c: &Cue, (name, play): (&str, &Play)) -> Played {
    let (x, level) = sounded(ctx, name, play, round_nd(play.dur + 0.3, 2))
        .map_err(|e| MusicError::new(H, format!("{}: {e}", c.what)))?;
    let mut x = x.to_vec();
    if ctx.engine2_of(name).is_none() {
        x = by_hand(x, play)?;
    }
    x = match c.warp {
        Warp::None => x,
        Warp::Sway(far, often) => music::vibrato(&x, -far, often, -1.0)?,
        Warp::Flat(by) => music::bend(&x, -by, 0.0, 0.001)?,
        Warp::Sags(far, a, z) => music::bend(&x, -far, a, z)?,
    };
    let x = upto(x, c.stop - c.t);
    let (gain, most, lift) = if ctx.composed_on() {
        (c.gain, OWN, LIFT[0])
    } else {
        (CLASSIC.0 * c.gain, f64::INFINITY, LIFT[1])
    };
    // (what is alone in a silence is all on the effects' bus: on its own the mix would turn it down)
    let own = if c.alone { 0.0 } else { gain.min(most) };
    for (bus, g) in [(bus, own), ("fx", lift * (gain - own))] {
        if g > 0.0 {
            mix.place(bus, &Sig::Mono(x.clone()), c.t, TUNE_GAIN * level * g, c.pan);
        }
    }
    Ok(())
}

/// Its part on one side of a fight.
#[derive(Clone, Copy, Debug)]
pub(super) struct HeraldPart {
    k: usize,
}

impl HeraldPart {
    /// The part, if the Trumpet of this fight is the Herald.
    pub(super) fn of(ctx: &MusicCtx, k: usize) -> Option<HeraldPart> {
        (ctx.rec.form(k) == FORM).then_some(HeraldPart { k })
    }

    fn when(ctx: &MusicCtx) -> When {
        When::new(&ctx.show.grid, ctx.show.t_ko, ctx.show.t_hs, ctx.show.t_solo)
    }

    /// A little to its own side.
    fn pan(&self) -> f64 {
        if self.k == 0 { -0.15 } else { 0.15 }
    }

    /// The part of the fight, up to the K.O.
    fn plan<'a>(&self, ctx: &'a MusicCtx) -> Result<Plan<'a>, MusicError> {
        let mine: Vec<&Event> = ctx
            .rec
            .events
            .iter()
            .take_while(|e| e.t <= ctx.show.t_ko + 0.01)
            .filter(|e| e.who() == Some(self.k) && e.kind.starts_with("tp"))
            // (thirty and sixty times a second: where things are, and nothing to hear)
            .filter(|e| {
                !matches!(
                    e.kind.as_str(),
                    "tp_pose" | "tp_at" | "tpc_roll" | "tpc_shadow" | "tpc_wheel"
                )
            })
            .collect();
        Plan::new(&ctx.harmony, ctx.show.grid.beat, ctx.show.t_ko, self.pan()).all(&mine)
    }

    /// Puts the cues into the mix, its horn on `bus`.
    fn sound(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str, cues: &[Cue]) -> Played {
        for c in cues {
            match &c.make {
                Make::Thing(x) => {
                    let gain = if ctx.composed_on() { c.gain } else { CLASSIC.1 * c.gain };
                    mix.place("fx", &Sig::Mono(upto(x.clone(), c.stop - c.t)), c.t, gain, c.pan);
                }
                Make::Horn(play) => blown(ctx, mix, bus, c, (&ctx.cfg[self.k].pp, play))?,
                Make::Foe(play) => blown(ctx, mix, bus, c, (&ctx.cfg[1 - self.k].pp, play))?,
            }
        }
        Ok(())
    }

    /// The fight: everybody gives way where the part wants it, and then it plays.
    pub(super) fn give_way(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str) -> Played {
        let plan = self.plan(ctx)?;
        let names: Vec<String> = mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        for name in &names {
            // (its own written notes and the effects go only in a full silence)
            let all = name != bus && name != "fx";
            let dips: Vec<Dip> = plan.dips.iter().filter(|d| all || d.hush).copied().collect();
            give(mix.gives_way(name), &dips);
        }
        self.sound(ctx, mix, bus, &plan.cues)
    }
}

/// The bus `b` gives way: where two dips meet, as far down as the deeper one.
fn give(b: &mut [[f64; 2]], dips: &[Dip]) {
    let Some(from) = dips.iter().map(|d| d.a).reduce(f64::min) else {
        return;
    };
    let to = dips.iter().map(|d| d.z).fold(from, f64::max);
    let (i0, i1) = ((from.max(0.0) * SRF) as usize, (to.max(0.0) * SRF) as usize + 1);
    for (i, s) in b.iter_mut().enumerate().take(i1).skip(i0) {
        let t = i as f64 / SRF;
        let g = dips.iter().map(|d| d.gain(t)).fold(1.0, f64::min);
        *s = s.map(|v| v * g);
    }
}
