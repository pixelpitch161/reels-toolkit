//! The second form's part in the score: NO PEEKING (`bf_sim::brain::marimba`). **The tune is always missing its last note, and
//! the enemy is that note.**
//!
//! **NO PEEKING** (`party_sound/bars.rs`): a line of the Mexican hat dance a bar, three notes a beat for the spin, the stagger
//! and the wind-up, and the tenth is the WHACK. Whoever is not hit is not a note: a dead *tok* on the floor. Every cone buzzes
//! like the gourd of a charleo marimba, and higher than the one before it.
//!
//! **YOUR TURN** (`party_sound/turns.rs`): the hat dance's da-DUM, which the ball stamps; the two claps are the enemy, who hits
//! the post and then itself. The second time no claps come, and then they come from behind.
//!
//! **GRANDMA'S TURN**: a line without a last note, and the band stops. Slippers, four slow chords, the clasp of a handbag, and a
//! beat of nothing at all but the Dad's camera. The BONK is what the chords were waiting for.
//!
//! **EVERYBODY'S TURN** (`party_sound/star.rs`): the song of the piñata, whose last step never comes; silence; one sweet; and
//! the children, who bring La Cucaracha and do not get to its end either. From then on every WHACK is that end.
//!
//! As the fight goes on there are more hands (thirds, then a bass and chords), never higher notes. The end
//! (`party_sound/ends.rs`) has the last note at last: it is the Marimba itself.
//!
//! The tunes are in `party_sound/tunes.rs`, everything that is not a bar in `party_sound/foley.rs`. Nobody sings a word.

use std::collections::BTreeSet;

use bf_core::dmath;
use bf_core::event::{Event, Value};
use bf_core::harmony::{Harmony, HarmonyError};
use bf_core::py::{py_max, round_nd};
use bf_core::show::Show;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::player::{TUNE_GAIN, sounded};
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::Played;
use bf_sound::voice::engine2::play::{Mallet, Play, Swell, Technique};

use self::tunes::Tunes;
use super::voice::bar;
use super::when::When;

mod bars;
mod ends;
mod foley;
mod meanwhile;
mod star;
#[cfg(test)]
mod tests;
mod tunes;
mod turns;

/// The name the part's errors carry.
const H: &str = "MARIMBA";
/// Its bars: C2 to C7.
const LOW: i32 = 36;
const HIGH: i32 = 96;
/// What sounds while the band is silent goes on the effects' bus: on its own the mix would turn it down for the rest of the
/// fight, for standing so far over the band. Turned up by this there, under Composed and under Classic.
const ALONE: [f64; 2] = [3.4, 1.4];
/// How long a bar rings on after its note, seconds.
const RINGS: f64 = 1.1;

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// Number `i` of an event as the design's table counts them (3 is the first one after the side), and 0 where there is none.
fn num(e: &Event, i: usize) -> f64 {
    match e.fields.get(i.wrapping_sub(2)) {
        Some(Value::Int(v)) => *v as f64,
        Some(Value::Float(v)) if v.is_finite() => *v,
        _ => 0.0,
    }
}

fn int(e: &Event, i: usize) -> i64 {
    num(e, i).round() as i64
}

/// The band gives way from `a` to `z`, down to `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dip {
    a: f64,
    z: f64,
    to: f64,
    /// The same for the enemy's own notes, and for the effects and whatever of its own is still ringing.
    foe: f64,
    own: f64,
    /// A full silence: what this part plays in it goes where it is heard.
    hush: bool,
    /// How long it takes to go, seconds.
    goes: f64,
}

/// What is left of the other effects in a full silence, and of the enemy's notes.
const HUSHED: f64 = 0.1;
const FAR: f64 = 0.06;

/// How long the band takes to go when it is told to, and to come back, seconds.
const GOES: f64 = 0.05;
const COMES: f64 = 0.03;

/// Everybody holds their breath before a blow for so many seconds, and takes a part of them to do it. What is left of the band
/// then, of the enemy's notes and of the Marimba's own: before a WHACK, and before one of the great moments of the fight.
const BREATH: f64 = 0.6;
const DRAWN: f64 = 0.1;
const HELD: [f64; 3] = [0.42, 0.3, 1.0];
const HELD_LONG: [f64; 3] = [0.12, 0.08, 0.5];

impl Dip {
    fn gain(&self, t: f64, to: f64) -> f64 {
        let down = ((t - self.a) / self.goes).clamp(0.0, 1.0);
        let up = ((t - self.z + COMES) / COMES).clamp(0.0, 1.0);
        1.0 - (1.0 - to) * (down - up).max(0.0)
    }
}

/// Where a sound goes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Out {
    /// Its own bus.
    Own,
    Fx,
    /// Heard while the band is silent ([`ALONE`]).
    Alone,
}

/// What makes a sound.
#[derive(Clone, Debug)]
enum Make {
    Bar(Box<Play>),
    Foley(Vec<f64>),
}

/// One sound of the part. A bar's gain is in notes of its tune: 1 is as loud as one of those.
#[derive(Clone, Debug)]
struct Cue {
    what: &'static str,
    t: f64,
    out: Out,
    make: Make,
    gain: f64,
    pan: f64,
    /// A hand on the bar: from here on it does not ring any more.
    until: f64,
}

/// A bar struck as hard as `vel` and left for `secs`.
fn tone(midi: i32, secs: f64, vel: f64) -> Play {
    Play::plain(
        f64::from(midi.clamp(LOW, HIGH)),
        round_nd(secs.max(0.05), 3),
        round_nd(vel, 1),
    )
}

/// A bar struck with everything there is.
fn hard(midi: i32, secs: f64) -> Play {
    Play {
        accent: 0.8,
        mallet: Some(Mallet::HardYarn),
        ..tone(midi, secs, 1.0)
    }
}

/// The mallet stays on the bar: a note without a ring.
fn dead(midi: i32, vel: f64) -> Play {
    Play {
        technique: Technique::DeadStroke,
        ..tone(midi, 0.05, vel)
    }
}

/// The stick on the edge of the bar: a click with hardly a note in it.
fn shaft(midi: i32, vel: f64) -> Play {
    Play {
        technique: Technique::Shaft,
        ..tone(midi, 0.05, vel)
    }
}

/// A bar rolled for `secs`, from `a` to `b` of its strength.
fn roll(midi: i32, secs: f64, vel: f64, a: f64, b: f64) -> Play {
    let play = Play {
        technique: Technique::Roll,
        mallet: Some(Mallet::SoftYarn),
        ..tone(midi, secs, vel)
    };
    Play {
        swell: Some(Swell {
            from: a,
            to: b,
            over: play.dur,
        }),
        ..play
    }
}

/// The part as it is worked out from the fight's events, before a note of it is played.
struct Plan<'a> {
    tunes: Tunes<'a>,
    beat: f64,
    t_ko: f64,
    pan: f64,
    cues: Vec<Cue>,
    dips: Vec<Dip>,
    /// How many lines it has played.
    lines: usize,
    /// How many hands play: 1, with thirds 2, with a bass and chords 3.
    hands: usize,
    /// How big the mallet's head is.
    head: f64,
    /// The last notes of its lines, each at its time.
    ends: Vec<(f64, i32)>,
    /// The sixteenths on which a sweet has already been heard: at most four a beat.
    sweets: BTreeSet<i64>,
    /// The mallet of this bar is already on its way up (the fight says so three times).
    wound: bool,
}

impl<'a> Plan<'a> {
    fn new(harmony: &'a Harmony, beat: f64, t_ko: f64, pan: f64) -> Plan<'a> {
        Plan {
            tunes: Tunes { harmony, beat },
            beat,
            t_ko,
            pan,
            cues: Vec::new(),
            dips: Vec::new(),
            lines: 0,
            hands: 1,
            head: 1.0,
            ends: Vec::new(),
            sweets: BTreeSet::new(),
            wound: false,
        }
    }

    fn all(mut self, mine: &[&Event]) -> Result<Self, MusicError> {
        for (i, e) in mine.iter().enumerate() {
            let later = &mine[i + 1..];
            let which = e.kind.split('_').next().unwrap_or_default();
            match which {
                "mb" => self.no_peeking(e, later),
                "mba" => self.your_turn(e, later),
                "mbb" => self.grandma(e, later),
                "mbc" => self.everybody(e, later),
                _ => Ok(()),
            }
            .map_err(bad)?;
        }
        self.meanwhile();
        Ok(self)
    }

    /// `t` on the twelfth of a beat it is meant for (an event comes up to a step after its beat), or as it is. A twelfth, for
    /// a line has three notes a beat and a sweet four.
    fn on(&self, t: f64) -> f64 {
        let part = self.beat / 12.0;
        let near = |step: f64| (t / (step * part)).round() * step * part;
        [12.0, 6.0, 4.0, 3.0]
            .into_iter()
            .map(near)
            // (what comes with the K.O. is not put after it)
            .find(|q| (q - t).abs() < 0.03 && (*q <= self.t_ko || t > self.t_ko))
            .unwrap_or(t)
    }

    fn cue(&mut self, what: &'static str, t: f64, make: Make, gain: f64, pan: f64) {
        if !(0.0..=self.t_ko + 0.01).contains(&t) || gain <= 0.0 {
            return;
        }
        let alone = self.dips.iter().any(|d| d.hush && d.a - 1e-6 <= t && t < d.z - 1e-6);
        let out = match make {
            _ if alone => Out::Alone,
            Make::Bar(_) => Out::Own,
            Make::Foley(_) => Out::Fx,
        };
        self.cues.push(Cue {
            what,
            t,
            out,
            make,
            gain,
            pan,
            until: f64::INFINITY,
        });
    }

    /// Nothing of what is called `what` is heard after `z`: hands on all the bars.
    fn damp(&mut self, what: &str, z: f64) {
        for c in self.cues.iter_mut().filter(|c| c.what == what && c.t < z) {
            c.until = c.until.min(z);
        }
    }

    fn bar(&mut self, what: &'static str, t: f64, play: Play, gain: f64) {
        // (as the instrument stands: its low bars a little to one side, its high ones to the other)
        let lean = (play.midi - 66.0) / 30.0 * 0.12;
        let pan = (self.pan + lean).clamp(-1.0, 1.0);
        self.cue(what, t, Make::Bar(Box::new(play)), gain, pan);
    }

    /// Several bars at once, all struck the same way.
    fn bars(&mut self, what: &'static str, t: f64, notes: &[i32], play: impl Fn(i32) -> Play, gain: f64) {
        let mut notes = notes.to_vec();
        notes.sort_unstable();
        notes.dedup();
        for m in &notes {
            let play = Play {
                together: notes.len().min(8) as u8,
                ..play(*m)
            };
            self.bar(what, t, play, gain);
        }
    }

    fn fx(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64) {
        self.cue(what, t, Make::Foley(x), gain, self.pan);
    }

    fn fx_at(&mut self, what: &'static str, t: f64, x: Vec<f64>, gain: f64, pan: f64) {
        self.cue(what, t, Make::Foley(x), gain, pan);
    }

    /// Air that is through at `t`.
    fn air(&mut self, t: f64, secs: f64, high: f64, gain: f64) {
        let x = synth::whoosh(secs.max(0.03), 260.0, high, true, seed_at(t) + 3);
        self.fx("air", t - secs, x, gain);
    }

    /// A glissando over the bars from `from` to `to`, over `secs`.
    fn gliss(
        &mut self,
        what: &'static str,
        t: f64,
        from: i32,
        to: i32,
        secs: f64,
        gain: f64,
    ) -> Result<(), HarmonyError> {
        let mut notes = self.tunes.bars(t, from.min(to).max(LOW), from.max(to).min(HIGH))?;
        if from > to {
            notes.reverse();
        }
        let n = notes.len().max(1) as f64;
        // (no faster than a mallet drawn over the bars can be heard)
        let every = notes.len().div_ceil(((secs / 0.026) as usize).max(3)).max(1);
        for (j, m) in notes.iter().enumerate().step_by(every) {
            let u = j as f64 / n;
            self.bar(what, t + u * secs, tone(*m, 0.08, 0.6 + 0.2 * u), gain);
        }
        Ok(())
    }

    /// THWOCK: what is heard of a WHACK besides its note, and the mallet coming down.
    fn thwock(&mut self, t: f64, size: f64, gain: f64) {
        self.air(t, 0.17, 1900.0, 0.3 * gain);
        self.fx("whack", t, foley::whack(size, seed_at(t)), gain);
    }

    /// A sweet lies on the floor from `t` on: a small high note, if there is room for one more on that sixteenth.
    fn sweet(&mut self, t: f64, which: i64, gain: f64) -> bool {
        let s16 = (t / (0.25 * self.beat)).round() as i64;
        if !self.sweets.insert(s16) {
            return false;
        }
        let at = s16 as f64 * 0.25 * self.beat;
        let j = which.rem_euclid(10) as usize;
        let pan = 0.5 * ((j * 7 % 10) as f64 / 4.5 - 1.0);
        self.cue(
            "sweet",
            at,
            Make::Foley(foley::sweet(j as f64 / 9.0, seed_at(at))),
            0.7 * gain,
            pan,
        );
        let note = Play {
            mallet: Some(Mallet::Rubber),
            ..tone(self.tunes.tiny(j), 0.12, 0.5)
        };
        self.cue("sweet", at, Make::Bar(Box::new(note)), 0.34 * gain, pan);
        true
    }

    /// The band is silent from `a` until `z`, and so is nearly everything else.
    fn silence(&mut self, a: f64, z: f64) {
        if z > a {
            self.dips.push(Dip {
                a,
                z,
                to: 0.0,
                foe: FAR,
                own: HUSHED,
                hush: true,
                goes: GOES,
            });
        }
    }

    /// And from `a` until `z` there is really nothing.
    fn nothing(&mut self, a: f64, z: f64) {
        if z > a {
            self.dips.push(Dip {
                a,
                z,
                to: 0.0,
                foe: 0.0,
                own: 0.0,
                hush: true,
                goes: GOES,
            });
        }
    }

    /// The band makes room from `a` until `z`, and the enemy's notes do.
    fn room(&mut self, a: f64, z: f64, to: f64, foe: f64) {
        if z > a {
            self.dips.push(Dip {
                a,
                z,
                to,
                foe,
                own: 1.0,
                hush: false,
                goes: GOES,
            });
        }
    }

    /// Everybody holds their breath before the blow at `t` (`held`: how much of it is left, and for how many seconds).
    fn breath(&mut self, t: f64, held: [f64; 3], secs: f64) {
        self.dips.push(Dip {
            a: t - secs,
            z: t,
            to: held[0],
            foe: held[1],
            own: held[2],
            hush: false,
            goes: DRAWN.min(0.4 * secs),
        });
    }

    fn silent(&self, t: f64) -> bool {
        self.dips.iter().any(|d| d.hush && d.a <= t && t < d.z)
    }
}

/// The first of `later` that is one of `kinds`.
fn first<'e>(later: &[&'e Event], kinds: &[&str]) -> Option<&'e Event> {
    later.iter().find(|e| kinds.contains(&e.kind.as_str())).copied()
}

/// When whatever is going on is over at the latest: a new bar or a new move begins, or something broke it off.
fn over_by(later: &[&Event]) -> f64 {
    first(later, &["mb_bar", "mb_off", "mba_start", "mbb_start", "mbc_start"]).map_or(f64::INFINITY, |e| e.t)
}

/// Its part on one side of a fight.
#[derive(Clone, Copy, Debug)]
pub(super) struct PartyPart {
    k: usize,
}

impl PartyPart {
    /// The part, if the Marimba of this fight is at the party.
    pub(super) fn of(ctx: &MusicCtx, k: usize) -> Option<PartyPart> {
        ctx.rec
            .events
            .iter()
            .any(|e| e.kind == "mb_pose" && e.who() == Some(k))
            .then_some(PartyPart { k })
    }

    fn when(show: &Show) -> When {
        When::new(&show.grid, show.t_hs)
    }

    fn blank<'a>(&self, ctx: &'a MusicCtx, t_ko: f64) -> Plan<'a> {
        // (a little to its own side)
        let pan = if self.k == 0 { -0.12 } else { 0.12 };
        Plan::new(&ctx.harmony, ctx.show.grid.beat, t_ko, pan)
    }

    /// The part of the fight, up to the K.O.
    fn plan<'a>(&self, ctx: &'a MusicCtx) -> Result<Plan<'a>, MusicError> {
        let mine: Vec<&Event> = ctx
            .rec
            .events
            .iter()
            .take_while(|e| e.t <= ctx.show.t_ko + 0.01)
            .filter(|e| {
                e.kind.starts_with("mb")
                    && e.who() == Some(self.k)
                    // (these come every frame)
                    && !matches!(e.kind.as_str(), "mb_pose" | "mbb_fly" | "mbc_star")
            })
            .collect();
        self.blank(ctx, ctx.show.t_ko).all(&mine)
    }

    /// Puts the cues into the mix, its bars on `bus`.
    fn sound<'c>(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str, cues: impl Iterator<Item = &'c Cue>) -> Played {
        let name = &ctx.cfg[self.k].pp;
        let built = ctx.engine2_of(name);
        let lift = ALONE[usize::from(!ctx.composed_on())];
        for c in cues {
            let (bus, up) = match c.out {
                Out::Own => (bus, 1.0),
                Out::Fx => ("fx", 1.0),
                Out::Alone => ("fx", lift),
            };
            match &c.make {
                Make::Foley(x) => mix.place("fx", &Sig::Mono(x.clone()), c.t, c.gain, c.pan),
                Make::Bar(play) => {
                    let (mut x, level) = match built {
                        Some(i) => {
                            let rings = i.natural(play).min(play.dur + RINGS);
                            let (x, level) = sounded(ctx, name, play, round_nd(rings, 2))
                                .map_err(|e| MusicError::new(H, format!("{}: {e}", c.what)))?;
                            (x.to_vec(), level)
                        }
                        // (as the first form's bars are played there)
                        None => (classic(play), 1.0),
                    };
                    if c.until.is_finite() {
                        damped(&mut x, c.until - c.t);
                    }
                    mix.place(bus, &Sig::Mono(x), c.t, TUNE_GAIN * level * c.gain * up, c.pan);
                }
            }
        }
        Ok(())
    }

    pub(super) fn play(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str) -> Played {
        let plan = self.plan(ctx)?;
        self.sound(ctx, mix, bus, plan.cues.iter().filter(|c| c.out != Out::Alone))
    }

    /// The band's silences, and then what sounds in them.
    pub(super) fn give_way(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str) -> Played {
        let plan = self.plan(ctx)?;
        let foe = ctx.bus_of(&ctx.cfg[1 - self.k].name);
        let names: Vec<String> = mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        // (its own notes and the effects are what the band makes room for; in a full silence the effects go too, and what is
        // still ringing of its own)
        for name in &names {
            let b = mix.gives_way(name);
            // (where two of them meet the deeper one counts, not both)
            let mut gains = vec![1.0_f64; b.len()];
            for d in &plan.dips {
                let to = match name {
                    _ if name == "fx" || name == bus => d.own,
                    _ if *name == foe => d.foe,
                    _ => d.to,
                };
                let i0 = ((d.a.max(0.0) * SRF) as usize).min(b.len());
                let i1 = ((d.z.max(0.0) * SRF) as usize).clamp(i0, b.len());
                for (i, g) in gains.iter_mut().enumerate().take(i1).skip(i0) {
                    *g = g.min(d.gain(i as f64 / SRF, to));
                }
            }
            for (s, g) in b.iter_mut().zip(gains) {
                s[0] *= g;
                s[1] *= g;
            }
        }
        self.sound(ctx, mix, bus, plan.cues.iter().filter(|c| c.out == Out::Alone))
    }

    /// The end, if it has won: on the solo's bus.
    pub(super) fn won(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mut plan = self.blank(ctx, f64::MAX);
        plan.pan = 0.0;
        plan.won(&Self::when(ctx.show)).map_err(bad)?;
        self.sound(ctx, mix, "solo", plan.cues.iter())
    }

    /// The end, if it has lost.
    pub(super) fn lost(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str) -> Played {
        let mut plan = self.blank(ctx, f64::MAX);
        plan.lost(&Self::when(ctx.show)).map_err(bad)?;
        self.sound(ctx, mix, bus, plan.cues.iter())
    }

    /// The VS card: a little hop, and it whacks its own panel.
    pub(super) fn card(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str) -> Played {
        let mut plan = self.blank(ctx, f64::MAX);
        plan.card(2.0 * ctx.show.grid.beat).map_err(bad)?;
        self.sound(ctx, mix, bus, plan.cues.iter())
    }
}

/// A hand on the bar `after` seconds.
fn damped(x: &mut Vec<f64>, after: f64) {
    let fade = (0.03 * SRF) as usize;
    let n = ((after.max(0.0) * SRF) as usize + fade).min(x.len());
    x.truncate(n);
    for (i, v) in x.iter_mut().rev().enumerate().take(fade.min(n)) {
        *v *= i as f64 / fade as f64;
    }
}

/// A bar as Classic has it, which is struck in one way only: a dead stroke and a click are cut out of it, and a roll is made of
/// strokes.
fn classic(play: &Play) -> Vec<f64> {
    let hard = play.vel * (1.0 + 0.3 * play.accent);
    let quick = match play.technique {
        Technique::Roll => {
            let n = ((play.dur / 0.06) as usize).max(1);
            let mut x = vec![0.0; ((play.dur + 0.6) * SRF) as usize];
            for j in 0..n {
                let u = j as f64 / n as f64;
                let g = play.swell.map_or(1.0, |s| s.from + (s.to - s.from) * u);
                let from = (0.06 * j as f64 * SRF) as usize;
                for (a, b) in x.iter_mut().skip(from).zip(bar(play.midi, 0.6 * g * hard, 0.05)) {
                    *a += b;
                }
            }
            return x;
        }
        Technique::DeadStroke => 0.018,
        Technique::Shaft => 0.005,
        _ => return bar(play.midi, hard, play.dur),
    };
    let mut x = bar(play.midi, hard, play.dur);
    for (i, v) in x.iter_mut().enumerate() {
        *v *= dmath::exp(-(i as f64 / SRF) / quick);
    }
    x
}

/// When a solo of the winner may begin, for the last note of the fight's tune is the Dad's: seconds.
pub(super) fn free_from(show: &Show) -> f64 {
    let w = PartyPart::when(show);
    w.bonk + 0.9 * w.beat
}

/// How many bars its written solo waits for that, when it has won a fight as the second form.
pub(crate) fn solo_waits(show: &Show) -> usize {
    let from = free_from(show);
    (0..3)
        .find(|n| show.t_solo + *n as f64 * show.grid.bar > from)
        .unwrap_or(3)
}
