//! GLOCKENSPIEL's part: one small, pretty tap on steel, and something far too big happens to you. Every bar its ball flies off
//! rings a chord tone, higher each time, and the hit is the low answer: the chord's root in brass with a heavy thump under
//! it. A sail past the enemy is one tiny wrong grace note; a bar the enemy touches is a dead clack.
//!
//! Its specials are little scenes (`sound/specials.rs`): MAGIC BELLS is three bells and a polka the enemy has to stamp to;
//! JOUST a town-hall clock's fanfare over hooves, the lance's groan, and the clockwork running down; RING THE BELL a scale of
//! seven notes that stops one short, a silence of the whole band, one polite tap, and the missing eighth note as the bell
//! lands on the enemy's head.
//!
//! When it wins, "WINS!" is a flourish up the chord, and the clockwork rooster of the picture ([`super::rooster`]) comes out of
//! its house and crows three times over the solo. On the VS card its mallets play the tune they are seen to play.
//!
//! What is struck is played on its own instrument (Gk1, Voice Engine 2, under Composed), let ring until a chord comes that
//! does not hold the note ([`Pen::ring`]) and into the part's tone stage at [`HEAD`] of its level, so its strokes keep their
//! peaks. What is heavy is a drum's: the low thumps and noise the ring's other big moves use, on `fx`.

use std::collections::BTreeMap;
use std::sync::Arc;

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_core::harmony::HarmonyError;
use bf_core::py::round_nd;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::written::NoteKind;
use bf_sound::music::{ColourArgs, MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::{Bed, BedHook, Played, Sound};
use bf_sound::voice::engine2::play::{Mallet, Mute, Pedals, Play, Technique};

mod specials;

use super::{panel, rooster};

/// The name the part's errors carry.
const H: &str = "GLOCKENSPIEL";

/// How loud a note goes into the part's tone stage, scaled back up after it (as MARIMBA's: the stage's curve would take the
/// top off every stroke).
const HEAD: f64 = 0.35;

/// The longest a written note rings on, s; and one that backs the other's tune: a music box's, so its broken chords do not
/// pile up into the loudest thing there is.
const RING_ON: f64 = 1.2;
const BACK_ON: f64 = 0.25;

/// The lowest note of its tings, and the highest: above A6 a phone's speaker makes steel sharp.
const LOW: i32 = 77;
const HIGH: i32 = 93;
/// From here up lies the chord's root that answers a phrase (F4: an octave under its bars, a big bell's note).
const ANSWER: i32 = 65;

/// How far left or right the ring's left and right corners sound.
const WIDE: f64 = 0.55;

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (t.max(0.0) * 1000.0) as u64 % 9973
}

/// Where a spot of the ring (x, z) sounds: its place across the screen.
fn pan_of(x: f64, z: f64) -> f64 {
    ((x - z) * std::f64::consts::FRAC_1_SQRT_2 / 2.9).clamp(-1.0, 1.0) * WIDE
}

/// How long a stroke of note `m` at `t` may ring, s: to the first beat whose chord does not hold it, at most `most`. `None`
/// for a note its own chord does not hold.
fn rings(ctx: &MusicCtx, m: i32, t: f64, most: f64) -> Result<Option<f64>, MusicError> {
    let h = &ctx.harmony;
    let holds = |at: f64| -> Result<bool, MusicError> {
        let pcs = h.chord_pcs(h.chord_at(at + 1e-6)).map_err(bad)?;
        Ok(pcs.contains(&m.rem_euclid(12)))
    };
    if !holds(t)? {
        return Ok(None);
    }
    let beat = ctx.show.grid.beat;
    let mut next = ((t / beat + 1e-6).floor() + 1.0) * beat;
    while next < t + most {
        if !holds(next)? {
            return Ok(Some((next - t).max(0.15)));
        }
        next += beat;
    }
    Ok(Some(most))
}

/// GLOCKENSPIEL's part.
#[derive(Clone, Copy, Debug)]
pub struct GlockenspielSound {
    k: usize,
}

/// What a scene plays with: the part, the mix, and the time after which nothing starts any more (a move that is broken off,
/// the K.O.).
struct Pen<'a, 'c> {
    part: &'a GlockenspielSound,
    ctx: &'a MusicCtx<'c>,
    mix: &'a mut Mix,
    bus: String,
    until: f64,
}

impl Pen<'_, '_> {
    /// `t` on the beat's grid when it is as good as on it (a frame or two off), else `t` itself: a hit is heard when it is seen.
    fn at(&self, t: f64) -> f64 {
        let q = self.ctx.q16(t);
        if (q - t).abs() < 0.03 { q } else { t }
    }

    /// The chord tones from `lo` to `hi` at `t`.
    fn tones(&self, lo: i32, hi: i32, t: f64) -> Result<Vec<i32>, MusicError> {
        let h = &self.ctx.harmony;
        h.chord_tones(lo, hi, h.chord_at(t)).map_err(bad)
    }

    /// The root of the chord at `t`, the first from `lo` up.
    fn root(&self, lo: i32, t: f64) -> Result<i32, MusicError> {
        let h = &self.ctx.harmony;
        h.root_above(h.chord_at(t), lo).map_err(bad)
    }

    /// The first three tones of the chord at `t` from its root up, the root from `lo` up: root, third, fifth.
    fn triad(&self, lo: i32, t: f64) -> Result<[i32; 3], MusicError> {
        let r = self.root(lo, t)?;
        let tones = self.tones(r, r + 11, t)?;
        let at = |i: usize, or: i32| tones.get(i).copied().unwrap_or(r + or);
        Ok([r, at(1, 4), at(2, 7)])
    }

    /// Step `deg` of the scale over the chord at `t`, counted from its root, the root from `lo` up.
    fn step(&self, lo: i32, deg: usize, t: f64) -> Result<i32, MusicError> {
        let h = &self.ctx.harmony;
        let r = self.root(lo, t)?;
        let scale = h.scale_notes(r, r + 24, Some(h.chord_at(t))).map_err(bad)?;
        Ok(scale.get(deg).copied().unwrap_or(r + 2 * deg as i32))
    }

    /// `play` on its instrument at `t`, through its tone, at `gain`.
    fn bar(&mut self, play: &Play, t: f64, gain: f64, pan: f64) -> Played {
        if t > self.until {
            return Ok(());
        }
        let ctx = self.ctx;
        let pp = &ctx.cfg[self.part.k].pp;
        // a stopped bar is heard only as long as its damp lasts
        let stopped = match play.mute {
            Mute::Muted => Some(0.45),
            Mute::Choked | Mute::Clipped => Some(play.dur.max(0.0) + 0.3),
            _ if play.technique == Technique::DeadStroke => Some(0.25),
            _ => play.pedals.lift.map(|s| s + 0.5),
        };
        let long = ctx.engine2_of(pp).map_or(play.dur + 0.4, |i| i.natural(play));
        let cap = round_nd(stopped.map_or(long, |s| s.min(long)).max(0.05), 2);
        let x = ctx.note_played(pp, play, cap)?;
        let g = ctx.inst_gain(pp)?;
        let x: Vec<f64> = x.iter().map(|v| if g > 0.0 { v / g } else { 0.0 }).collect();
        let (x, lead, _) = self.part.colour(ctx, &x, t, 1.0, &self.part.colour_args())?;
        self.mix.place(&self.bus, &Sig::Mono(x), t, gain * lead, pan);
        Ok(())
    }

    /// A bar struck and let ring, until a chord comes that does not hold it.
    fn ring(&mut self, m: i32, vel: f64, mallet: Mallet, t: f64, gain: f64, pan: f64) -> Played {
        // (a low bar rings under everything that follows, so not as long as a high one)
        let most = if m < LOW { 1.3 } else { 2.0 };
        let secs = round_nd(rings(self.ctx, m, t, most)?.unwrap_or(0.4), 3);
        let play = Play {
            mallet: Some(mallet),
            pedals: Pedals {
                lift: Some(secs),
                ..Pedals::SUSTAIN
            },
            ..Play::plain(f64::from(m), secs, vel)
        };
        self.bar(&play, t, gain, pan)
    }

    /// A bar struck and stopped by the hand after `secs`.
    #[allow(clippy::too_many_arguments)]
    fn stopped(&mut self, m: i32, vel: f64, mallet: Mallet, secs: f64, t: f64, gain: f64, pan: f64) -> Played {
        let play = Play {
            mallet: Some(mallet),
            mute: Mute::Choked,
            ..Play::plain(f64::from(m), round_nd(secs, 3), vel)
        };
        self.bar(&play, t, gain, pan)
    }

    /// A bar struck under its cloth: a music box's note.
    fn box_note(&mut self, m: i32, vel: f64, t: f64, gain: f64, pan: f64) -> Played {
        let play = Play {
            mallet: Some(Mallet::Rubber),
            mute: Mute::Muted,
            ..Play::plain(f64::from(m), 0.3, vel)
        };
        self.bar(&play, t, gain, pan)
    }

    /// A bar struck dead, the ball left lying on it: a clack.
    fn dead(&mut self, m: i32, vel: f64, mallet: Mallet, t: f64, gain: f64, pan: f64) -> Played {
        let play = Play {
            mallet: Some(mallet),
            technique: Technique::DeadStroke,
            ..Play::plain(f64::from(m), 0.1, vel)
        };
        self.bar(&play, t, gain, pan)
    }

    /// A tick of the clockwork: the stick's shaft on a bar's edge.
    fn tick(&mut self, m: i32, t: f64, gain: f64, pan: f64) -> Played {
        let play = Play {
            technique: Technique::Shaft,
            mute: Mute::Choked,
            ..Play::plain(f64::from(m), 0.05, 1.0)
        };
        self.bar(&play, t, gain, pan)
    }

    /// A roll on a bar for `secs`, swelling from `from` of its strength to all of it.
    #[allow(clippy::too_many_arguments)]
    fn roll(&mut self, m: i32, vel: f64, from: f64, secs: f64, t: f64, gain: f64, pan: f64) -> Played {
        let play = Play {
            technique: Technique::Roll,
            mute: Mute::Choked,
            swell: Some(bf_sound::voice::engine2::play::Swell {
                from,
                to: 1.0,
                over: secs,
            }),
            ..Play::plain(f64::from(m), round_nd(secs, 3), vel)
        };
        self.bar(&play, t, gain, pan)
    }

    /// An effect on the shared bus.
    fn fx(&mut self, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        if t <= self.until && !x.is_empty() {
            self.mix.place("fx", &Sig::Mono(x), t, gain, pan);
        }
    }

    /// The same on its own bus: heard where the shared one is hushed.
    fn near(&mut self, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        if t <= self.until {
            self.mix.place(&self.bus, &Sig::Mono(x), t, gain, pan);
        }
    }

    /// A blow, `w` heavy (1: a slam): the low thump, its body (what a small speaker has of it), the knock on top, and a breath of noise 10 ms behind, so the note
    /// it comes with is heard first.
    fn blow(&mut self, t: f64, w: f64, pan: f64) {
        let seed = seed_at(t);
        self.fx(
            synth::thud(0.24 + 0.26 * w, 120.0 - 25.0 * w, 42.0 - 10.0 * w, seed),
            t,
            0.58 * w,
            0.5 * pan,
        );
        self.fx(synth::thud(0.26, 210.0, 88.0, seed + 2), t, 0.33 * w * w, 0.7 * pan);
        self.fx(synth::thud(0.13, 420.0, 160.0, seed + 1), t, 0.24 * w, pan);
        self.fx(synth::hat(0.2, true), t + 0.01, 0.06 * w, pan);
    }

    /// Bar `m` struck as hard as it can be, beside the drums and not on its own bus (whose peaks are held down so that a tune
    /// stays even): the few notes that are to stand out from all the others. Stopped after `secs`.
    fn steel(&mut self, m: i32, secs: f64, t: f64, gain: f64, pan: f64) -> Played {
        let own = std::mem::replace(&mut self.bus, "fx".to_string());
        let played = self.stopped(m, 1.0, Mallet::Brass, secs, t, gain, pan);
        self.bus = own;
        played
    }

    /// The mallet's hard head on somebody's: a short, dry knock, `w` hard.
    fn head(&mut self, t: f64, w: f64, pan: f64) {
        let seed = seed_at(t);
        self.fx(synth::thud(0.05, 1350.0, 560.0, seed + 3), t, 0.30 * w, pan);
        self.fx(synth::thud(0.10, 620.0, 230.0, seed + 4), t, 0.28 * w, pan);
    }

    /// The theme's own big drum, where it has one.
    fn boom(&mut self, bed: &dyn Bed, t: f64, gain: f64) -> Played {
        if t <= self.until && bed.has(BedHook::Boom) {
            bed.boom(self.ctx, self.mix, t, gain)?;
        }
        Ok(())
    }
}

impl GlockenspielSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> GlockenspielSound {
        GlockenspielSound { k }
    }

    /// The pen for this part on `bus` until `until`.
    fn pen<'a, 'c>(&'a self, ctx: &'a MusicCtx<'c>, mix: &'a mut Mix, bus: &str, until: f64) -> Pen<'a, 'c> {
        Pen {
            part: self,
            ctx,
            mix,
            bus: bus.to_string(),
            until,
        }
    }

    /// The written note `play` at `t` backs the other fighter's tune.
    fn backs(&self, ctx: &MusicCtx, play: &Play, t: f64) -> bool {
        let part = ctx.written.as_ref().and_then(|w| w.parts.get(self.name(ctx)));
        part.is_some_and(|p| {
            let at = p.notes.partition_point(|n| n.t < t - 1e-6);
            p.notes[at..]
                .iter()
                .take_while(|n| n.t <= t + 1e-6)
                .any(|n| n.play.midi == play.midi && matches!(n.kind, NoteKind::Backing | NoteKind::Restrike))
        })
    }

    /// Its events to the K.O.
    fn mine<'e>(&self, ctx: &MusicCtx<'e>) -> Vec<&'e Event> {
        let t_ko = ctx.show.t_ko;
        ctx.rec
            .events
            .iter()
            .take_while(|e| e.t <= t_ko + 0.01)
            .filter(|e| e.who() == Some(self.k))
            .collect()
    }

    /// RICOCHET: a chord tone on each bar, rising through the phrase, and the low answer where it hits.
    fn ricochet(&self, pen: &mut Pen, mine: &[&Event]) -> Played {
        let beat = pen.ctx.show.grid.beat;
        // the note of each bar that lies there, the last one struck, and the phrase
        let mut notes: BTreeMap<i64, i32> = BTreeMap::new();
        let mut last = LOW - 1;
        let mut phrase = -1;
        // (a phrase may be broken off while it still stands on a bar: then it does not fly)
        let breaks: Vec<f64> = mine.iter().filter(|e| e.kind == "gr_break").map(|e| e.t).collect();
        for e in mine {
            let t = pen.at(e.t);
            match e.kind.as_str() {
                "gr_plan" => {
                    let n = e.i(9).max(0) as usize;
                    // a phrase that is laid anew half way goes on rising
                    let mut floor = if e.i(3) == phrase {
                        last
                    } else if n <= 2 {
                        LOW + 1
                    } else {
                        LOW - 1
                    };
                    phrase = e.i(3);
                    let mut coming = Vec::with_capacity(n);
                    for j in 0..n {
                        let (bar, when) = (e.i(10 + 7 * j), pen.at(e.f(16 + 7 * j)));
                        floor = pen.next_up(floor, when)?;
                        notes.insert(bar, floor);
                        coming.push(floor);
                    }
                    last = coming.first().map_or(last, |m| m - 1);
                    // the bars tip up: their notes, hardly there, where its tune leaves room
                    for (j, m) in coming.iter().take(2).enumerate() {
                        let when = t + 0.5 * beat * j as f64;
                        if pen.ctx.written_at(self.name(pen.ctx), when).is_none() {
                            pen.box_note(*m, 0.35, when, 0.16, 0.0)?;
                        }
                    }
                }
                "gr_ting" => {
                    let (bar, i) = (e.i(3), e.i(6));
                    let m = match notes.get(&bar) {
                        Some(m) if *m > last => *m,
                        _ => pen.next_up(last, t)?,
                    };
                    notes.insert(bar, m);
                    last = m;
                    let vel = (0.66 + 0.08 * i as f64).min(0.9);
                    pen.ring(m, vel, Mallet::Plastic, t, 0.36, pan_of(e.f(4), e.f(5)))?;
                }
                // it leaves for the enemy: a breath of air that swells into the hit
                "gr_fly" if e.i(9) == 1 && !breaks.iter().any(|&b| (e.t..e.f(7)).contains(&b)) => {
                    let secs = (e.f(8) - e.f(7)).clamp(0.06, 0.5);
                    let x = synth::whoosh(secs, 500.0, 2600.0, true, seed_at(t));
                    pen.fx(x, e.f(7), 0.10, pan_of(e.f(5), e.f(6)));
                }
                "gr_hit" => {
                    let pan = pan_of(e.f(3), e.f(4));
                    if e.i(7) == 1 {
                        // the last of the phrase: its hard head on the enemy, the root, low, and its octave, and the steel's own
                        // body under them; from behind the fifth too, off every bar the whole chord, bigger each time
                        let w = match e.i(8) {
                            3 => 1.5,
                            1 => 1.25,
                            _ => 1.0,
                        };
                        let [r, third, fifth] = pen.triad(ANSWER, t)?;
                        pen.ring(r, 1.0, Mallet::Brass, t, 0.46 * w, pan)?;
                        pen.ring(r + 12, 0.95, Mallet::Brass, t, 0.30 * w, pan)?;
                        if w > 1.0 {
                            pen.ring(fifth, 0.9, Mallet::Brass, t + 0.012, 0.26, pan)?;
                        }
                        if w > 1.2 {
                            pen.ring(third, 0.9, Mallet::Brass, t + 0.024, 0.26, pan)?;
                        }
                        pen.blow(t, 0.95 * w, pan);
                        pen.head(t, 2.2 * w, pan);
                        pen.steel(r, 0.55 * w, t, w, pan)?;
                        pen.fx(synth::chime(f64::from(r - 12), 0.8 * w), t, 0.56 * w, pan);
                        last = LOW - 1;
                    } else {
                        // a rally's tap, or a hit that came too early: the bar's note an octave down, and a small knock
                        let m = if last - 12 >= ANSWER { last - 12 } else { last.max(LOW) };
                        pen.ring(m, 0.7, Mallet::Plastic, t, 0.26, pan)?;
                        pen.blow(t, 0.35, pan);
                    }
                }
                // it sails past them: one tiny grace note, a semitone off
                "gr_dodge" => {
                    let wrong = pen.next_up(last, t)? + 1;
                    pen.stopped(wrong, 0.45, Mallet::Rubber, 0.05, t, 0.24, pan_of(e.f(3), e.f(4)))?;
                }
                "gr_miss" => {
                    let pan = pan_of(e.f(3), e.f(4));
                    pen.fx(synth::whoosh(0.28, 500.0, 2200.0, false, seed_at(t)), t, 0.06, pan);
                }
                // the enemy plays a ringing bar: a dead clack, and it stings
                "gr_touch" => {
                    let pan = pan_of(e.f(4), e.f(5));
                    let m = notes.get(&e.i(3)).copied().unwrap_or(LOW);
                    pen.dead(m, 0.9, Mallet::Plastic, t, 0.45, pan)?;
                    pen.fx(synth::thud(0.05, 700.0, 320.0, seed_at(t)), t, 0.07, pan);
                }
                // a bar of the fallen tower lands
                "gr_lay" => {
                    let pan = pan_of(e.f(4), e.f(5));
                    pen.fx(synth::thud(0.10, 260.0, 95.0, seed_at(t)), e.t, 0.13, pan);
                    pen.tick(LOW, e.t, 0.5, pan)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// "WINS!": up the chord, and the root over a big bell.
    fn flourish(&self, pen: &mut Pen, t: f64) -> Played {
        let s16 = pen.ctx.show.grid.s16;
        let [r, third, fifth] = pen.triad(LOW, t)?;
        for (j, m) in [r, third, fifth].into_iter().enumerate() {
            let at = t + 0.5 * s16 * j as f64;
            pen.stopped(m, 0.8 + 0.05 * j as f64, Mallet::Plastic, 0.3, at, 0.34, 0.0)?;
        }
        let top = t + 1.5 * s16;
        pen.ring(r + 12, 1.0, Mallet::Brass, top, 0.44, 0.0)?;
        pen.ring(r, 0.95, Mallet::Brass, top, 0.32, 0.0)?;
        pen.fx(synth::chime(f64::from(r - 24), 2.4), top, 0.16, 0.0);
        Ok(())
    }

    /// When the rooster crows: the picture's times. (It comes out only for the winner.)
    fn crows(ctx: &MusicCtx) -> Option<[f64; 3]> {
        let grid = &ctx.show.grid;
        rooster::crows(ctx.show.t_ko, grid.beat, grid.t_glide)
    }

    /// The clock house comes up and its doors open; the clockwork rooster crows three times, up the chord to the third, held,
    /// and down to the root, a roll of its bars with each; the doors fall shut.
    fn rooster(&self, pen: &mut Pen) -> Played {
        let Some(times) = GlockenspielSound::crows(pen.ctx) else {
            return Ok(());
        };
        let first = times[0];
        for j in 0..7 {
            let t = first - 1.05 + 0.055 * j as f64;
            pen.fx(synth::thud(0.025, 620.0 + 40.0 * j as f64, 380.0, 70 + j), t, 0.05, 0.0);
        }
        for (dt, g) in [(0.0, 0.10), (0.03, 0.08)] {
            pen.fx(synth::thud(0.07, 340.0, 150.0, 78), first - 0.64 + dt, g, 0.0);
            pen.fx(
                synth::thud(0.09, 270.0, 105.0, 79),
                times[2] + 0.76 + 0.09 + dt,
                1.4 * g,
                0.0,
            );
        }
        let beat = pen.ctx.show.grid.beat;
        for (i, t) in times.into_iter().enumerate() {
            // its pipe calls an octave over its bars: a small bird, clear of the tune under it
            let [r, third, fifth] = pen.triad(LOW - 1, t)?;
            let last = i == 2;
            let calls = [fifth, r + 12, third + 12, r + 12].map(f64::from);
            // no longer than its beak is open, and never into the next one
            let secs = f64::min(if last { 0.72 } else { 0.56 }, 0.95 * beat);
            pen.fx(crow(calls, secs, seed_at(t)), t, 0.17 + 0.015 * i as f64, 0.0);
            let quick = QUICK * secs;
            pen.roll(
                third,
                0.85,
                0.6,
                (HELD_TO - 2.0 * QUICK) * secs,
                t + 2.0 * quick,
                0.16,
                0.0,
            )?;
            if last {
                pen.ring(r, 0.9, Mallet::Brass, t + HELD_TO * secs, 0.30, 0.0)?;
                pen.ring(r - 12, 0.95, Mallet::Brass, t + HELD_TO * secs, 0.30, 0.0)?;
            }
        }
        Ok(())
    }

    /// The solo makes room for each crow: down a little under it, and back.
    fn make_room(ctx: &MusicCtx, mix: &mut Mix) {
        const DOWN: f64 = 0.5;
        const RAMP: f64 = 0.06;
        let Some(times) = GlockenspielSound::crows(ctx) else {
            return;
        };
        if mix.bus("solo").is_none() {
            return;
        }
        let bus = mix.bus_mut("solo");
        for t in times {
            let (a, b) = (t - RAMP, t + 0.6);
            let i0 = (a.max(0.0) * bf_sound::SRF) as usize;
            let i1 = (((b + RAMP) * bf_sound::SRF) as usize).min(bus.len());
            for (i, f) in bus.iter_mut().enumerate().take(i1).skip(i0) {
                let at = i as f64 / bf_sound::SRF;
                let g = 1.0 - (1.0 - DOWN) * ((at - a) / RAMP).min((b + RAMP - at) / RAMP).clamp(0.0, 1.0);
                f[0] *= g;
                f[1] *= g;
            }
        }
    }

    /// The tune its two mallets play on the VS card (`panel.rs`), from the name's slam until the doors open: a music box, soft
    /// under the band's hits. Its eighths are the picture's (two pictures of the card's 15 a second), taken to the nearest
    /// even part of a beat, so that it is in time with the band.
    fn card_tune(&self, pen: &mut Pen, from: f64) -> Played {
        let grid = &pen.ctx.show.grid;
        let seen = 2.0 / 15.0;
        let eighth = grid.beat / (grid.beat / seen).round().max(1.0);
        for round in 0..4 {
            for (picture, bar) in panel::TUNE {
                let t = eighth * (picture + round * panel::PICTURES) as f64 / 2.0;
                if t < from + 0.02 || t > grid.t_doors.0 {
                    continue;
                }
                let m = pen.step(LOW - 3, bar, 0.0)?;
                pen.box_note(m, 0.75, t, 0.24, 0.0)?;
                pen.box_note(m + 12, 0.6, t, 0.11, 0.0)?;
            }
        }
        Ok(())
    }
}

impl Pen<'_, '_> {
    /// The next chord tone above `m` at `t` (from the register's top it starts again an octave down), the one after it if that
    /// grates against what its own tune plays just then.
    fn next_up(&self, m: i32, t: f64) -> Result<i32, MusicError> {
        let ups = self.tones(m + 1, m + 13, t)?;
        let tune = self.ctx.written_at(self.part.name(self.ctx), t);
        let grates = |n: i32| tune.is_some_and(|w| matches!((n - w).rem_euclid(12), 1 | 2 | 10 | 11));
        let mut n = ups
            .iter()
            .copied()
            .take(2)
            .find(|n| !grates(*n))
            .or(ups.first().copied())
            .unwrap_or(m + 4);
        while n > HIGH + 3 {
            n -= 12;
        }
        Ok(n)
    }
}

/// The first two notes of a crow, each this much of it, and how far into it the third is held.
const QUICK: f64 = 0.16;
const HELD_TO: f64 = 0.80;

/// A clockwork rooster's crow of `secs`: two short notes, a long one that shakes, a fall. A little pipe with a bellows behind
/// it: a soft reed-like tone, some air, and the bellows' clack.
fn crow(notes: [f64; 4], secs: f64, seed: u64) -> Vec<f64> {
    let sr = bf_sound::SRF;
    let n = (secs * sr) as usize;
    let air = synth::bp(&synth::noise(seed, n), 1200.0, 4200.0, 2);
    let f = notes.map(synth::mtof);
    let (a, b, c) = (QUICK, 2.0 * QUICK, HELD_TO);
    let mut ph = 0.0;
    (0..n)
        .map(|i| {
            let (t, u) = (i as f64 / sr, i as f64 / n as f64);
            // each note slides up into its pitch; the long one shakes; the last falls away
            let (from, to, at, len) = if u < a {
                (f[0] * 0.8, f[0], u / a, a)
            } else if u < b {
                (f[1] * 0.85, f[1], (u - a) / (b - a), b - a)
            } else if u < c {
                (f[2] * 0.85, f[2], (u - b) / (c - b), c - b)
            } else {
                (f[2], f[3] * 0.75, (u - c) / (1.0 - c), 1.0 - c)
            };
            let slide = if u < c {
                (at * len * secs / 0.045).min(1.0)
            } else {
                at * at
            };
            let shake = if u >= b && u < c {
                1.0 + 0.018 * dmath::sin(2.0 * PI * 17.0 * t) * at.min(0.5) * 2.0
            } else {
                1.0
            };
            ph += 2.0 * PI * (from + (to - from) * slide) * shake / sr;
            // the pipe speaks and stops with each note
            let gap = (at * len * secs / 0.010).min(1.0) * ((1.0 - at) * len * secs / 0.018).min(1.0);
            let loud = if u < b { 0.8 } else { 1.0 };
            let tone = dmath::sin(ph) + 0.30 * dmath::sin(2.0 * ph) + 0.10 * dmath::sin(3.0 * ph);
            let clack = air[i] * dmath::exp(-t / 0.006) * 0.8;
            (0.75 * tone + 0.35 * air[i]) * gap * loud + clack
        })
        .collect()
}

impl Sound for GlockenspielSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.0
    }

    fn send(&self) -> f64 {
        0.2
    }

    /// Its written notes sit 5 dB over the usual place: a struck note is loud for a moment only, and at the usual one its
    /// tune stood 9 dB under the tings of its own bars.
    fn written_gain(&self) -> f64 {
        0.64
    }

    fn band(&self) -> (f64, f64) {
        (500.0, 9000.0)
    }

    /// Steel does not growl: losing it only thins a little.
    fn colour_args(&self) -> ColourArgs {
        ColourArgs {
            cut0: 60.0,
            cut_span: 300.0,
            drive: 0.4,
            ..ColourArgs::default()
        }
    }

    /// Its written notes ring as its own strokes do: a tone of the chord until a chord comes that does not hold it, another
    /// to its written end, and then the pedal's felt, not a cut.
    fn written_note(&self, ctx: &MusicCtx, play: &Play, cap: f64, t: f64) -> Option<Result<Arc<[f64]>, MusicError>> {
        if play.mute != Mute::Open || play.technique == Technique::DeadStroke || ctx.engine2_of(H).is_none() {
            return None;
        }
        let m = play.midi.round() as i32;
        // a grace note and a roll end with the note; a stroke rings on
        let on = if play.dur > 0.08 && play.technique != Technique::Roll {
            rings(ctx, m, t, if self.backs(ctx, play, t) { BACK_ON } else { RING_ON })
        } else {
            Ok(None)
        };
        Some(on.and_then(|on| {
            let lift = round_nd(on.unwrap_or(0.0).max(play.dur), 3);
            let held = Play {
                pedals: Pedals {
                    lift: Some(lift),
                    ..Pedals::SUSTAIN
                },
                ..play.clone()
            };
            ctx.note_played(&ctx.cfg[self.k].pp, &held, round_nd(lift + 0.4, 2).max(cap))
        }))
    }

    /// Its tone, going in at [`HEAD`] of its level: its written notes too.
    fn colour(
        &self,
        ctx: &MusicCtx,
        x: &[f64],
        t: f64,
        drive_k: f64,
        args: &ColourArgs,
    ) -> Result<(Vec<f64>, f64, f64), MusicError> {
        let quiet: Vec<f64> = x.iter().map(|v| v * HEAD).collect();
        let (y, g, lead) = ctx.colour(&quiet, self.k, t, drive_k, args)?;
        Ok((y.iter().map(|v| v / HEAD).collect(), g, lead))
    }

    /// A small ting, and far too big a boom.
    fn title_blast(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t: f64) -> Played {
        let bus = self.bus(ctx);
        let mut pen = self.pen(ctx, mix, &bus, f64::INFINITY);
        let notes = match ctx.ff.music.title_hits.get(self.name(ctx)) {
            Some(h) => h.clone(),
            None => {
                let [r, third, fifth] = pen.triad(LOW, t)?;
                vec![r + 12, r, fifth, third]
            }
        };
        for (j, (m, g)) in notes.iter().zip([0.42, 0.34, 0.24, 0.20]).enumerate() {
            pen.ring(*m, 0.95, Mallet::Brass, t + 0.012 * j as f64, g, 0.0)?;
        }
        pen.fx(synth::thud(0.7, 90.0, 28.0, 7), t, 0.30, 0.0);
        self.card_tune(&mut pen, t)
    }

    /// The count: a music box's fifth on each beat, and up the chord into FIGHT!
    fn count_in(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let bus = self.bus(ctx);
        let grid = &ctx.show.grid;
        let mut pen = self.pen(ctx, mix, &bus, f64::INFINITY);
        let [r, third, fifth] = pen.triad(LOW, grid.bar)?;
        for (tc, _) in grid.count.iter().take(3) {
            pen.box_note(fifth, 0.7, *tc, 0.30, 0.0)?;
        }
        for (j, m) in [r, third, fifth].into_iter().enumerate() {
            let t = grid.t_fight - (3 - j) as f64 * grid.s16;
            pen.stopped(m, 0.7 + 0.1 * j as f64, Mallet::Plastic, grid.s16, t, 0.30, 0.0)?;
        }
        Ok(())
    }

    fn play(&self, ctx: &MusicCtx, bed: &dyn Bed, mix: &mut Mix) -> Played {
        let bus = self.bus(ctx);
        let mine = self.mine(ctx);
        let mut pen = self.pen(ctx, mix, &bus, ctx.show.t_ko + 0.01);
        self.ricochet(&mut pen, &mine)?;
        specials::play(&mut pen, bed, &mine)
    }

    /// Its domino tune runs down like a music box, slower and slower; the last note never comes.
    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        specials::hush(self, ctx, mix);
        let bus = self.bus(ctx);
        let mut pen = self.pen(ctx, mix, &bus, f64::INFINITY);
        let mut t = ctx.show.t_hs;
        let mut gap = 0.15;
        for (j, deg) in [7, 5, 4, 2].into_iter().enumerate() {
            let m = pen.step(LOW, deg, ctx.show.t_hs)?;
            let vel = 0.9 - 0.12 * j as f64;
            pen.stopped(m, vel, Mallet::Plastic, gap, t, 0.34, 0.15 - 0.1 * j as f64)?;
            pen.fx(synth::thud(0.08, 320.0, 120.0, 40 + j as u64), t, 0.10, 0.0);
            t += gap;
            gap *= 1.35;
        }
        Ok(())
    }

    /// "WINS!", and later the rooster.
    fn stinger(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, tw: f64) -> Played {
        specials::hush(self, ctx, mix);
        let mut pen = self.pen(ctx, mix, "solo", f64::INFINITY);
        self.flourish(&mut pen, tw)?;
        pen.bus = self.bus(ctx);
        self.rooster(&mut pen)
    }

    fn solo(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t0: f64) -> Played {
        // written by the composer: the player plays the solo
        if ctx.writes(self.name(ctx)) {
            return Ok(());
        }
        let grid = &ctx.show.grid;
        let mut pen = self.pen(ctx, mix, "solo", grid.t_reassemble - 0.05);
        for (bt, m, d) in ctx.solo(self.name(ctx))? {
            let ts = t0 + bt * grid.beat;
            if d >= 1.5 {
                pen.roll(m, 0.8, 0.7, d * grid.beat, ts, 0.36, 0.0)?;
            } else {
                pen.stopped(m, 0.95, Mallet::Plastic, d * grid.beat + 0.15, ts, 0.50, 0.0)?;
            }
        }
        Ok(())
    }

    /// Its bars jump back into their row: a run up them.
    fn reassemble(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let bus = self.bus(ctx);
        let grid = &ctx.show.grid;
        let run = ctx.harmony.scale_notes(LOW, LOW + 14, None).map_err(bad)?;
        let mut pen = self.pen(ctx, mix, &bus, f64::INFINITY);
        for (j, m) in run.iter().enumerate() {
            let tj = ctx.q16(grid.t_reassemble + (grid.t_glide - grid.t_reassemble) * j as f64 / run.len() as f64);
            pen.stopped(*m, 0.7, Mallet::Plastic, 0.2, tj, 0.26, 0.0)?;
        }
        Ok(())
    }

    /// Its line as a music box in eighths into the frame-0 slam.
    fn last_bar(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        if ctx.show.win == self.k {
            // (the solo has been played by now)
            GlockenspielSound::make_room(ctx, mix);
        }
        let bus = self.bus(ctx);
        let grid = &ctx.show.grid;
        let t30 = (grid.n_bars as f64 - 2.0) * grid.bar;
        let mut last = pen_low(ctx, t30)?;
        let mut pen = self.pen(ctx, mix, &bus, f64::INFINITY);
        for j in 2..16 {
            let tb = t30 + f64::from(j) * grid.beat / 2.0;
            last = ctx.line_at(self.name(ctx), tb)?.unwrap_or(last);
            pen.box_note(last, 0.8, tb, 0.32, 0.15)?;
        }
        Ok(())
    }
}

/// The chord's root at `t` in its register.
fn pen_low(ctx: &MusicCtx, t: f64) -> Result<i32, MusicError> {
    ctx.harmony.root_above(ctx.harmony.chord_at(t), LOW).map_err(bad)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_part_is_its_sides() {
        for k in [0, 1] {
            let part = GlockenspielSound::new(k);
            assert_eq!((part.k(), part.enemy()), (k, 1 - k));
        }
    }

    #[test]
    fn the_ring_is_heard_left_to_right() {
        // the screen's left and right corners, its middle, and toward the camera
        assert!(pan_of(-2.0, 2.0) < -0.5 && pan_of(2.0, -2.0) > 0.5);
        assert!(pan_of(0.0, 0.0).abs() < 1e-12 && pan_of(1.5, 1.5).abs() < 1e-12);
    }

    #[test]
    fn a_crow_climbs_holds_and_falls() {
        let x = crow([79.0, 84.0, 88.0, 84.0], 0.5, 3);
        assert_eq!(x.len(), 24_000);
        assert!(x.iter().all(|v| v.is_finite() && v.abs() < 2.0));
        // how often it swings through zero upward: its pitch
        let pitch = |a: f64, b: f64| {
            let s = &x[(a * 48_000.0) as usize..(b * 48_000.0) as usize];
            s.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f64 / (b - a)
        };
        let (first, held, end) = (pitch(0.05, 0.075), pitch(0.24, 0.39), pitch(0.47, 0.49));
        assert!(first < held && end < held, "{first} {held} {end}");
        assert!((held / synth::mtof(88.0) - 1.0).abs() < 0.1, "held {held} Hz");
    }
}
