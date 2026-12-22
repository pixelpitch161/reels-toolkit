//! How GLOCKENSPIEL's three specials sound (its part is `sound.rs`): MAGIC BELLS, JOUST and RING THE BELL, each a little scene
//! on the beat it starts on, its blows where the fight has them. A move that is broken off stops playing there.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_core::py::round_nd;
use bf_core::rng::Generator;
use bf_sound::mix::Mix;
use bf_sound::music::MusicCtx;
use bf_sound::synth;
use bf_sound::traits::{Bed, Played, Sound};
use bf_sound::voice::engine2::play::Mallet;

use super::{GlockenspielSound, LOW, Pen, pan_of, seed_at};

/// When the specials' moments come, in beats from their start, as the brain has them (`bf_sim::brain::glockenspiel::{joust,
/// tower}`; a test of bf-harness holds the two together).
pub mod beats {
    /// JOUST: they stand at their ends; the first pass is over; they set off again; the lance is on the enemy; it shatters;
    /// the corner.
    pub const READY: f64 = 2.0;
    pub const TURN: f64 = 4.0;
    pub const AGAIN: f64 = 5.0;
    pub const BEND: f64 = 6.5;
    pub const SHATTER: f64 = 7.0;
    pub const SLAM: f64 = 8.0;
    /// RING THE BELL: the see-saw has the enemy; the hammer; it hangs; the bell on its head; the floor.
    pub const CLIP: f64 = 1.0;
    pub const SMASH: f64 = 2.0;
    pub const HANG: f64 = 4.0;
    pub const DING: f64 = 5.5;
    pub const CRATER: f64 = 6.0;
}
use beats::{AGAIN, BEND, CLIP, CRATER, DING, HANG, READY, SHATTER, SLAM, SMASH, TURN};

/// Where along the rail the Glockenspiel's horse is heard at `b` beats, -1 to 1 in the way of its first pass.
fn along(b: f64) -> f64 {
    let ease = |u: f64| {
        let u = u.clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    if b < TURN {
        2.0 * ease((b - READY) / (TURN - READY)) - 1.0
    } else {
        1.0 - 1.1 * ease((b - AGAIN) / (SLAM - AGAIN))
    }
}

/// A special from its start: when it began, its beat, its events, and when the next thing of its own begins.
struct Scene<'a, 'e> {
    t0: f64,
    beat: f64,
    start: &'a Event,
    events: &'a [&'e Event],
}

impl Scene<'_, '_> {
    /// `b` beats into it.
    fn on(&self, b: f64) -> f64 {
        self.t0 + b * self.beat
    }
}

/// Every special in `mine`, its own events.
pub(super) fn play(pen: &mut Pen, bed: &dyn Bed, mine: &[&Event]) -> Played {
    let whole = pen.until;
    for (i, e) in mine.iter().enumerate() {
        let (stopped, scene): (&str, fn(&mut Pen, &dyn Bed, &Scene) -> Played) = match e.kind.as_str() {
            "gm_start" => ("gm_break", magic_bells),
            "gj_start" => ("gj_break", joust_scene),
            "gh_start" => ("gh_break", ring_the_bell),
            _ => continue,
        };
        let rest = &mine[i + 1..];
        // it plays on until it is broken off, or until the next thing of its own: the clockwork may run down after the end
        let end = rest
            .iter()
            .position(|n| n.kind == stopped || n.kind.ends_with("_start") || n.kind == "gr_ting")
            .unwrap_or(rest.len());
        pen.until = rest.get(end).map_or(whole, |n| (n.t - 0.02).min(whole));
        let s = Scene {
            t0: pen.at(e.f(3)),
            beat: e.f(4),
            start: e,
            events: &rest[..end],
        };
        scene(pen, bed, &s)?;
        pen.until = whole;
    }
    Ok(())
}

/// Its tune for the shoes: (step of the scale over the chord, sixteenths), four beats of a polka after Papageno's bells.
const DANCE: [(usize, u32); 9] = [(4, 2), (4, 2), (3, 2), (3, 2), (2, 1), (3, 1), (4, 2), (2, 1), (0, 3)];

/// MAGIC BELLS: three bells with a shoe's slap each, the clamp; a polka on the bars, a stamp and a low bell on every beat, the
/// heels between them, the soles hissing hotter each time; a roll that hangs in the air on the rope, the fall, a silence, and
/// the empty shoes: tap, tap, kick, and one polite ting.
fn magic_bells(pen: &mut Pen, bed: &dyn Bed, s: &Scene) -> Played {
    let foe = pan_of(s.start.f(7), s.start.f(8));
    let me = pan_of(s.start.f(5), s.start.f(6));
    // the bells, each with a big bell's hum under it
    let [r, third, fifth] = pen.triad(LOW, s.t0)?;
    for (j, m) in [r, third, fifth].into_iter().enumerate() {
        let t = s.on(0.5 * j as f64);
        pen.ring(m, 1.0, Mallet::Brass, t, 0.42, me)?;
        let hum = if t <= pen.until {
            synth::chime(f64::from(m - 24), 1.4)
        } else {
            Vec::new()
        };
        pen.fx(hum, t, 0.07, me);
        if j < 2 {
            // a shoe slaps down
            pen.fx(synth::thud(0.10, 260.0, 95.0, seed_at(t)), t, 0.15, foe);
            pen.fx(synth::hat(0.02, false), t, 0.05, foe);
        }
    }
    let mut stamps = 0;
    for e in s.events {
        let t = pen.at(e.t);
        let seed = seed_at(t);
        match e.kind.as_str() {
            // the shoes clamp shut: two thumps, a buckle, a handful of bars struck dead
            "gm_clamp" => {
                for (dt, g) in [(0.0, 0.24), (0.035, 0.20)] {
                    pen.fx(synth::thud(0.14, 180.0, 70.0, seed), t + dt, g, foe);
                }
                pen.fx(synth::hat(0.03, false), t + 0.035, 0.08, foe);
                for (j, dm) in [0, 2, 3, 5].into_iter().enumerate() {
                    pen.dead(LOW + dm, 0.8, Mallet::Plastic, t + 0.004 * j as f64, 0.14, foe)?;
                }
                dance(pen, s, me)?;
            }
            "gm_step" => {
                let (i, pan) = (e.i(3), pan_of(e.f(4), e.f(5)));
                stamps = stamps.max(i + 1);
                let hot = i.clamp(0, 3) as f64;
                pen.fx(synth::thud(0.16, 170.0, 62.0, seed), t, 0.26 + 0.02 * hot, pan);
                pen.fx(synth::thud(0.05, 620.0, 240.0, seed + 1), t, 0.10, pan);
                // the hot sole
                let hiss = synth::whoosh(0.26 + 0.05 * hot, 2600.0, 6500.0, false, seed);
                pen.fx(hiss, t + 0.015, 0.035 + 0.02 * hot, pan);
                // the low bell under the stamp, the root and the fifth in turn; its partner's heel after it
                let [r, _, fifth] = pen.triad(LOW - 12, t)?;
                let m = if i % 2 == 0 { r } else { fifth };
                pen.stopped(m, 0.85, Mallet::Rubber, 0.35 * s.beat, t, 0.24, pan)?;
                pen.fx(synth::thud(0.04, 520.0, 260.0, seed + 2), t + 0.5 * s.beat, 0.07, me);
            }
            // up on the rope: a roll on the fifth that cannot make up its mind, and the rope's creak
            "gm_edge" => {
                let pan = pan_of(e.f(3), e.f(4));
                let m = pen.triad(LOW, t)?[2];
                pen.roll(m, 0.8, 0.25, 0.62 * s.beat, t, 0.30, pan)?;
                pen.fx(creak(0.55 * s.beat, 34.0, 60.0, seed), t + 0.05, 0.10, pan);
                // and down
                let fall = 0.42 * s.beat;
                pen.fx(
                    synth::whoosh(fall.max(0.05), 300.0, 1900.0, false, seed),
                    t + s.beat - fall,
                    0.13,
                    pan,
                );
            }
            "gm_fall" => {
                let pan = pan_of(e.f(3), e.f(4));
                pen.blow(t, 1.0, pan);
                pen.boom(bed, t, 0.35)?;
                let [r, third, fifth] = pen.triad(LOW - 12, t)?;
                for (j, m) in [r, third, fifth, r + 12].into_iter().enumerate() {
                    pen.stopped(m, 0.95, Mallet::Brass, 0.14, t + 0.006 * j as f64, 0.24, pan)?;
                }
                // the empty shoes walk back
                for (b, g) in [(0.5, 0.06), (0.75, 0.08)] {
                    pen.fx(synth::thud(0.05, 480.0, 190.0, seed + 3), t + b * s.beat, g, pan);
                    pen.fx(synth::hat(0.015, false), t + b * s.beat, 0.03, pan);
                }
            }
            "gm_kick" => {
                let pan = pan_of(e.f(3), e.f(4));
                pen.blow(t, 0.55, pan);
                let m = pen.root(LOW + 6, t)?;
                pen.ring(m, 0.7, Mallet::Plastic, t, 0.36, pan)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// The polka, from the first stamp: its tune, and a music box's two notes off the beat.
fn dance(pen: &mut Pen, s: &Scene, pan: f64) -> Played {
    let mut at = 0;
    for (deg, len) in DANCE {
        let t = s.on(2.0 + f64::from(at) / 4.0);
        let m = pen.step(LOW, deg, t)?;
        let vel = if at % 4 == 0 { 0.9 } else { 0.72 };
        let secs = (f64::from(len) / 4.0 * 0.8 * s.beat).max(0.06);
        pen.stopped(m, vel, Mallet::Plastic, secs, t, 0.36, pan)?;
        at += len;
    }
    for j in 0..4 {
        let t = s.on(2.5 + f64::from(j));
        let [_, third, fifth] = pen.triad(LOW - 5, t)?;
        for m in [third, fifth] {
            pen.box_note(m, 0.6, t, 0.12, -pan)?;
        }
    }
    Ok(())
}

/// The town hall's fanfare: (which tone of the chord, when in beats, how long).
const FANFARE: [(usize, f64, f64); 6] = [
    (2, 0.0, 0.40),
    (2, 0.5, 0.15),
    (2, 0.75, 0.15),
    (3, 1.0, 0.40),
    (2, 1.5, 0.15),
    (4, 1.75, 0.80),
];
/// What the clock still plays as it runs down after the slam (beats after it), softer each time.
const RUNDOWN: [(usize, f64); 4] = [(3, 0.5), (2, 1.05), (1, 1.75), (0, 2.65)];

/// JOUST: the tower's low bell and a clockwork fanfare over two horses' hooves, two strides a beat; a rising line into the
/// first pass and its clash; a hush where the clock is wound; the second ride, higher and closer, the lance groaning as it
/// bends under a roll that swells; it shatters, splinters tinkling down; the corner; and the clockwork runs down.
fn joust_scene(pen: &mut Pen, bed: &dyn Bed, s: &Scene) -> Played {
    let way = s.start.f(5);
    // the riders' places: the Glockenspiel's, the enemy's the mirror image
    let side = |b: f64| way * along(b) * super::WIDE;
    let bell = synth::chime(f64::from(pen.root(48, s.t0)?), 2.6);
    pen.fx(bell, s.t0, 0.10, 0.0);
    let tones = pen.tones(LOW - 12, LOW + 12, s.t0)?;
    for (i, b, len) in FANFARE {
        let m = tones.get(i).copied().unwrap_or(LOW);
        let t = s.on(b);
        pen.stopped(m, 0.9, Mallet::Plastic, len * s.beat, t, 0.30, 0.0)?;
        if m + 12 <= LOW + 15 {
            pen.stopped(m + 12, 0.7, Mallet::Plastic, len * s.beat, t, 0.15, 0.0)?;
        }
    }
    // the works tick in eighths while they ride in, and are wound up in the hush after the turn, faster and faster
    for j in 0..4 {
        pen.tick(LOW + 5, s.on(0.25 + 0.5 * f64::from(j)), 0.55, 0.1)?;
    }
    for j in 0..7 {
        let b = 4.0 + 0.9 * (1.0 - dmath::pow(1.0 - f64::from(j) / 7.0, 1.6));
        pen.tick(LOW + j, s.on(b), 0.5 + 0.07 * f64::from(j), -0.1)?;
        pen.fx(synth::thud(0.03, 900.0, 520.0, 60 + j as u64), s.on(b), 0.035, -0.1);
    }
    // the hooves: they come in at a walk, ride, stand through the hush, ride again
    let mut stride = 0;
    let mut b = 0.0;
    while b < SLAM {
        let riding = (READY..TURN).contains(&b) || b >= AGAIN;
        let resting = (TURN..AGAIN).contains(&b) || (BEND..SHATTER).contains(&b);
        if !resting {
            let hard = if riding { 1.0 } else { 0.55 };
            hooves(pen, s, b, side(b), hard, stride);
            if b < BEND {
                hooves(pen, s, b + 0.25, -side(b), 0.85 * hard, stride + 1);
            }
        }
        stride += 2;
        b += 0.5;
    }
    // the first ride: up the chord in eighths; the second a step higher, in eighths, then sixteenths
    ride(pen, s, READY, 0.5, 2, LOW - 1, side)?;
    ride(pen, s, AGAIN, 0.5, 2, LOW - 1, side)?;
    ride(pen, s, AGAIN + 1.0, 0.25, 2, LOW + 6, side)?;
    for e in s.events {
        let t = pen.at(e.t);
        let seed = seed_at(t);
        match e.kind.as_str() {
            // the first pass: both are hit, steel on steel
            "gj_cross" => {
                let [r, third, fifth] = pen.triad(LOW, t)?;
                for (j, m) in [r, fifth, r + 12].into_iter().enumerate() {
                    pen.stopped(m, 1.0, Mallet::Brass, 0.3 * s.beat, t + 0.005 * j as f64, 0.30, 0.0)?;
                }
                pen.dead(third - 12, 1.0, Mallet::Brass, t, 0.3, 0.0)?;
                pen.blow(t, 0.7, 0.0);
                pen.fx(synth::whoosh(0.4, 500.0, 2600.0, false, seed), t + 0.03, 0.09, 0.0);
            }
            // the lance is on them and bends: the wood groans higher and higher under a roll that swells
            "gj_bend" => {
                let secs = (SHATTER - BEND) * s.beat;
                let pan = side(BEND);
                pen.fx(creak(secs, 30.0, 140.0, seed), t, 0.30, pan);
                pen.fx(synth::whoosh(secs, 250.0, 1600.0, true, seed), t, 0.10, pan);
                let fifth = pen.triad(LOW, t)?[2];
                pen.roll(fifth, 1.0, 0.25, secs, t, 0.34, pan)?;
            }
            "gj_shatter" => {
                let pan = pan_of(e.f(3), e.f(4));
                let [r, third, fifth] = pen.triad(LOW - 5, t)?;
                for (j, m) in [r, third, fifth, r + 12].into_iter().enumerate() {
                    pen.ring(m, 1.0, Mallet::Brass, t + 0.006 * j as f64, 0.27, pan)?;
                }
                pen.blow(t, 1.0, pan);
                pen.boom(bed, t, 0.3)?;
                pen.fx(synth::thud(0.07, 1500.0, 620.0, seed + 5), t, 0.14, pan);
                pen.fx(synth::crash(0.45), t + 0.01, 0.10, pan);
                splinters(pen, s, t, pan)?;
                // the enemy goes backwards off its horse
                let fly = (SLAM - SHATTER) * s.beat;
                pen.fx(
                    synth::whoosh(0.8 * fly, 350.0, 2000.0, false, seed + 6),
                    t + 0.2 * fly,
                    0.12,
                    1.5 * pan,
                );
            }
            "gj_slam" => {
                let pan = pan_of(e.f(3), e.f(4));
                pen.blow(t, 1.1, pan);
                pen.boom(bed, t, 0.4)?;
                pen.fx(synth::chime(f64::from(pen.root(43, t)?), 1.8), t, 0.12, pan);
                let tones = pen.tones(LOW - 6, LOW + 12, t)?;
                for (j, (i, b)) in RUNDOWN.into_iter().enumerate() {
                    let at = t + b * s.beat;
                    let m = tones.get(i).copied().unwrap_or(LOW);
                    let soft = 1.0 - 0.2 * j as f64;
                    pen.box_note(m, 0.75 * soft, at, 0.26 * soft, 0.0)?;
                    pen.tick(m, at - 0.12 * s.beat, 0.45 * soft, 0.0)?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// Two hoofbeats of a stride at `b` beats, da-dum.
fn hooves(pen: &mut Pen, s: &Scene, b: f64, pan: f64, hard: f64, stride: u64) {
    for (off, g, f) in [(-0.085, 0.6, 250.0), (0.0, 1.0, 190.0)] {
        let t = s.on(b + off).max(0.0);
        pen.fx(synth::thud(0.07, f, 0.36 * f, 100 + stride), t, 0.13 * g * hard, pan);
        pen.fx(
            synth::thud(0.025, 5.0 * f, 2.4 * f, 200 + stride),
            t,
            0.05 * g * hard,
            pan,
        );
    }
}

/// A line up the chord from above `from`, `n` notes every `gap` beats from `b`.
fn ride(pen: &mut Pen, s: &Scene, b: f64, gap: f64, n: u32, from: i32, side: impl Fn(f64) -> f64) -> Played {
    let mut m = from;
    for j in 0..n {
        let at = b + gap * f64::from(j);
        m = pen.tones(m + 1, m + 13, s.on(at))?.first().copied().unwrap_or(m + 4);
        let vel = 0.65 + 0.1 * f64::from(j);
        pen.stopped(m, vel, Mallet::Plastic, 0.8 * gap * s.beat, s.on(at), 0.32, side(at))?;
    }
    Ok(())
}

/// The lance's splinters: small high notes tumbling down after the blow, every way.
fn splinters(pen: &mut Pen, s: &Scene, t: f64, pan: f64) -> Played {
    let mut draw = Generator::new(seed_at(t));
    let falling: Vec<i32> = pen.tones(LOW + 4, LOW + 24, t)?.into_iter().rev().take(7).collect();
    let mut at = 0.10;
    for (j, m) in falling.into_iter().enumerate() {
        let aside = (pan + draw.uniform(-0.5, 0.5)).clamp(-0.8, 0.8);
        pen.box_note(m, 0.55 - 0.03 * j as f64, t + at, 0.12, aside)?;
        at += (0.05 + 0.012 * j as f64) * (0.8 + 0.4 * draw.random()) * s.beat / 0.43;
    }
    Ok(())
}

/// When the enemy, on its way up the tower, passes each of the seven bars, in beats from the start: slower and slower, as a
/// thing thrown up is; the eighth note, the bell, is out of its reach.
pub fn bar_beats() -> [f64; 7] {
    std::array::from_fn(|i| {
        let high = (i as f64 + 1.0) / 7.15;
        SMASH + (HANG - SMASH) * (1.0 - (1.0 - high).sqrt())
    })
}

/// The tower's scale: eight notes from the root of the chord its bell will ring in.
fn scale(pen: &Pen, s: &Scene) -> Result<[i32; 8], bf_sound::MusicError> {
    let ding = s.on(DING);
    let mut notes = [0; 8];
    for (deg, n) in notes.iter_mut().enumerate() {
        *n = pen.step(LOW - 3, deg, ding)?;
    }
    notes[7] = notes[0] + 12;
    Ok(notes)
}

/// RING THE BELL: the see-saw's clank, the tower's bars ratcheting up; the climb up the stick and the wobble; the hammer; a
/// scale of seven notes as the enemy flies past the bars, slower and slower; then nothing, the band gone too ([`hush`]); one
/// polite tap on the lowest bar, the bars shivering up; and the eighth note, the bell on its head. All the way down, a crater
/// with the bell over it; the tower comes down in a falling scale; the bell bursts.
fn ring_the_bell(pen: &mut Pen, bed: &dyn Bed, s: &Scene) -> Played {
    let me = pan_of(s.start.f(6), s.start.f(7));
    let foot = pan_of(s.start.f(10), s.start.f(11));
    let plate = pan_of(s.start.f(12), s.start.f(13));
    let notes = scale(pen, s)?;
    // the scoop, the bars popping up one after another, the clip
    pen.fx(synth::thud(0.14, 300.0, 110.0, 3), s.t0, 0.20, plate);
    pen.fx(synth::whoosh(0.8 * s.beat, 300.0, 1500.0, true, 4), s.t0, 0.06, plate);
    for j in 0..8 {
        let t = s.on(0.12 + 0.11 * j as f64);
        pen.box_note(notes[j], 0.55, t, 0.20, foot)?;
        pen.fx(synth::thud(0.035, 760.0, 380.0, 20 + j as u64), t, 0.06, foot);
    }
    pen.fx(synth::thud(0.09, 520.0, 200.0, 5), s.on(CLIP), 0.18, plate);
    pen.fx(synth::hat(0.05, false), s.on(CLIP), 0.07, plate);
    // the climb, then the wobble, two bars side by side, and over it goes
    for j in 0..3 {
        let t = s.on(1.12 + 0.14 * j as f64);
        pen.stopped(notes[2 * j], 0.55, Mallet::Rubber, 0.1 * s.beat, t, 0.28, me)?;
    }
    for j in 0..4 {
        let t = s.on(1.54 + 0.09 * f64::from(j));
        let m = notes[if j % 2 == 0 { 5 } else { 4 }];
        pen.stopped(m, 0.5, Mallet::Rubber, 0.07 * s.beat, t, 0.24, me)?;
    }
    let topple = 0.30 * s.beat;
    pen.fx(
        synth::whoosh(topple.max(0.05), 350.0, 1700.0, false, 6),
        s.on(SMASH) - topple,
        0.10,
        0.5 * me,
    );
    for e in s.events {
        let t = pen.at(e.t);
        let seed = seed_at(t);
        match e.kind.as_str() {
            // it is the hammer; the enemy goes up past the bars
            "gh_smash" => {
                pen.blow(t, 1.15, 0.5 * plate);
                pen.boom(bed, t, 0.4)?;
                pen.dead(notes[0] - 12, 1.0, Mallet::Brass, t, 0.40, 0.5 * plate)?;
                pen.fx(
                    synth::whoosh(1.1 * s.beat, 400.0, 2200.0, true, seed),
                    t + 0.02,
                    0.10,
                    foot,
                );
                for (j, b) in bar_beats().into_iter().enumerate() {
                    let vel = 0.92 - 0.05 * j as f64;
                    pen.ring_for(notes[j], vel, 1.1 * s.beat, s.on(b), 0.40, foot)?;
                }
            }
            // in the silence: one polite tap, and the bars shiver upward
            "gh_tap" => {
                pen.ring_for(notes[0], 0.5, 1.6 * s.beat, t, 0.42, foot)?;
                for j in 0..7 {
                    let at = t + (0.12 + 0.052 * j as f64) * s.beat;
                    pen.box_note(notes[j], 0.35 + 0.03 * j as f64, at, 0.17, foot)?;
                }
            }
            // the bell on its head: the note that was missing
            "gh_ding" => {
                pen.ring_for(notes[7], 1.0, 4.0 * s.beat, t, 0.52, plate)?;
                pen.ring_for(notes[7] - 12, 0.9, 4.0 * s.beat, t, 0.30, plate)?;
                pen.fx(synth::chime(f64::from(notes[7] - 24), 1.8), t, 0.12, plate);
                pen.fx(synth::thud(0.10, 480.0, 170.0, seed), t, 0.20, plate);
                let fall = (CRATER - DING) * s.beat;
                pen.fx(
                    synth::whoosh(0.85 * fall, 300.0, 2000.0, false, seed),
                    t + 0.15 * fall,
                    0.12,
                    plate,
                );
            }
            // all the way down, the bell over it
            "gh_crater" => {
                pen.blow(t, 1.35, plate);
                pen.boom(bed, t, 0.5)?;
                pen.fx(synth::thud(0.9, 70.0, 25.0, seed + 7), t, 0.34, 0.5 * plate);
                pen.fx(synth::chime(f64::from(notes[0] - 24), 2.2), t, 0.14, plate);
                pen.ring_for(notes[0] - 12, 1.0, 2.0 * s.beat, t, 0.40, plate)?;
                // the tower comes down: its scale, falling faster than it rose, each bar with a clatter
                for j in 0..8 {
                    let at = t + (0.16 + 0.095 * j as f64) * s.beat;
                    let aside = foot * (1.0 - 0.28 * j as f64);
                    pen.ring_for(notes[7 - j], 0.75, 0.8 * s.beat, at, 0.28, aside)?;
                    pen.fx(synth::thud(0.05, 420.0, 170.0, seed + 8 + j as u64), at, 0.08, aside);
                }
            }
            // the bell bursts: a cracked low clang, the whole chord, and its shards
            "gh_burst" => {
                pen.blow(t, 1.15, plate);
                pen.boom(bed, t, 0.45)?;
                pen.fx(cracked(f64::from(notes[0] - 24), 1.3, seed), t, 0.20, plate);
                let [r, third, fifth] = pen.triad(LOW - 5, t)?;
                for (j, m) in [r, third, fifth, r + 12].into_iter().enumerate() {
                    pen.ring(m, 1.0, Mallet::Brass, t + 0.005 * j as f64, 0.24, plate)?;
                }
                pen.fx(synth::crash(0.6), t + 0.01, 0.10, plate);
                splinters(pen, s, t, plate)?;
            }
            _ => {}
        }
    }
    Ok(())
}

impl Pen<'_, '_> {
    /// A bar struck and let ring for `secs`, whatever the chord.
    fn ring_for(&mut self, m: i32, vel: f64, secs: f64, t: f64, gain: f64, pan: f64) -> Played {
        let mallet = if vel >= 0.9 { Mallet::Brass } else { Mallet::Plastic };
        self.stopped(m, vel, mallet, round_nd(secs, 3), t, gain, pan)
    }
}

/// A wooden thing bent till it groans: it slips and catches `from` to `to` times a second, each catch knocking its two ways of
/// humming, a little unevenly, louder and higher as the strain grows.
fn creak(secs: f64, from: f64, to: f64, seed: u64) -> Vec<f64> {
    let sr = bf_sound::SRF;
    let n = (secs.max(0.05) * sr) as usize;
    let mut draw = Generator::new(seed);
    let mut out = vec![0.0; n];
    let mut t = 0.0;
    while t < secs {
        let u = t / secs;
        let (f, loud) = (340.0 + 260.0 * u, (0.35 + 0.65 * u) * (0.7 + 0.6 * draw.random()));
        let i0 = (t * sr) as usize;
        for (j, y) in out[i0.min(n)..].iter_mut().take((0.05 * sr) as usize).enumerate() {
            let s = j as f64 / sr;
            let hum = dmath::sin(2.0 * PI * f * s) * dmath::exp(-s / 0.009)
                + 0.6 * dmath::sin(2.0 * PI * 2.37 * f * s) * dmath::exp(-s / 0.005);
            *y += loud * hum * (s / 0.0006).min(1.0);
        }
        t += (0.75 + 0.5 * draw.random()) / (from + (to - from) * u * u);
    }
    let fade = (0.012 * sr) as usize;
    for (j, y) in out.iter_mut().rev().take(fade).enumerate() {
        *y *= j as f64 / fade as f64;
    }
    out
}

/// A cast bell of MIDI note `m` with a crack in it: its partials beat against each other and are soon gone.
fn cracked(m: f64, secs: f64, seed: u64) -> Vec<f64> {
    let sr = bf_sound::SRF;
    let f = synth::mtof(m);
    let mut draw = Generator::new(seed);
    // a bell's hum, prime, tierce, quint and nominal, each split in two by the crack
    let mut partials = Vec::with_capacity(12);
    for (r, a, d) in [
        (0.5, 0.5, 0.5),
        (1.0, 0.8, 0.35),
        (1.19, 0.7, 0.28),
        (1.5, 0.4, 0.22),
        (2.0, 0.8, 0.25),
        (2.7, 0.4, 0.14),
    ] {
        for split in [0.985, 1.02] {
            partials.push((f * r * split, 0.5 * a, d * secs, draw.random() * 2.0 * PI));
        }
    }
    let n = (secs * sr) as usize;
    (0..n)
        .map(|i| {
            let t = i as f64 / sr;
            let x: f64 = partials
                .iter()
                .map(|(f, a, d, ph)| a * dmath::sin(2.0 * PI * f * t + ph) * dmath::exp(-t / d))
                .sum();
            x * (t / 0.001).min(1.0) * ((secs - t) / 0.03).min(1.0)
        })
        .collect()
}

/// How far the band goes down in RING THE BELL's silence, over how long, s.
const HUSH: f64 = 0.05;
const DOWN: f64 = 0.16;

/// Its silences: from where the enemy hangs to where the bell lands on it, or the move is broken off, or the fight ends.
fn silences(part: &GlockenspielSound, ctx: &MusicCtx) -> Vec<(f64, f64)> {
    let mine = part.mine(ctx);
    let mut out = Vec::new();
    for (i, e) in mine.iter().enumerate() {
        if e.kind == "gh_hang" {
            let end = mine[i + 1..]
                .iter()
                .find(|n| matches!(n.kind.as_str(), "gh_ding" | "gh_break" | "gh_end"))
                .map_or(ctx.show.t_ko, |n| n.t);
            out.push((e.t, end.min(ctx.show.t_ko) - 0.004));
        }
    }
    out
}

/// The gain the band has at `t` around a silence `(a, b)`: down over [`DOWN`], back at once with the bell.
fn hush_gain(t: f64, a: f64, b: f64) -> f64 {
    if t < a || t >= b {
        1.0
    } else {
        1.0 - (1.0 - HUSH) * ((t - a) / DOWN).min(1.0)
    }
}

/// RING THE BELL's silence: every bus but its own falls away while the enemy hangs there. (After every part has played.)
pub(super) fn hush(part: &GlockenspielSound, ctx: &MusicCtx, mix: &mut Mix) {
    let quiet = silences(part, ctx);
    if quiet.is_empty() {
        return;
    }
    let own = part.bus(ctx);
    let sr = bf_sound::SRF;
    let names: Vec<String> = mix.bus_names().iter().map(|s| (*s).to_string()).collect();
    for name in names.iter().filter(|n| **n != own) {
        let bus = mix.bus_mut(name);
        for &(a, b) in &quiet {
            let (i0, i1) = ((a * sr) as usize, ((b * sr) as usize).min(bus.len()));
            for (i, f) in bus.iter_mut().enumerate().take(i1).skip(i0) {
                let g = hush_gain(i as f64 / sr, a, b);
                f[0] *= g;
                f[1] *= g;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_enemy_passes_the_bars_slower_and_slower() {
        let b = bar_beats();
        assert!(b[0] > SMASH + 0.05 && b[6] < HANG - 0.1, "{b:?}");
        let gaps: Vec<f64> = b.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(gaps.windows(2).all(|g| g[1] > g[0]), "{gaps:?}");
        assert!(gaps[5] > 2.0 * gaps[0]);
    }

    #[test]
    fn the_dance_fills_the_four_stamps() {
        assert_eq!(DANCE.iter().map(|d| d.1).sum::<u32>(), 16);
    }

    #[test]
    fn a_lance_groans_louder_until_it_breaks() {
        let x = creak(0.25, 30.0, 140.0, 5);
        assert_eq!(x.len(), 12_000);
        let rms = |s: &[f64]| (s.iter().map(|v| v * v).sum::<f64>() / s.len() as f64).sqrt();
        assert!(rms(&x[8_000..11_000]) > 1.5 * rms(&x[..3_000]));
        assert!(x.iter().all(|v| v.is_finite() && v.abs() < 4.0));
    }

    #[test]
    fn the_silence_ends_at_once() {
        assert_eq!(hush_gain(0.99, 1.0, 2.0), 1.0);
        assert!((hush_gain(1.5, 1.0, 2.0) - HUSH).abs() < 1e-12);
        assert_eq!(hush_gain(2.0, 1.0, 2.0), 1.0);
    }

    #[test]
    fn a_cracked_bell_is_soon_gone() {
        let x = cracked(53.0, 1.3, 9);
        let loud = |a: f64, b: f64| {
            x[(a * 48_000.0) as usize..(b * 48_000.0) as usize]
                .iter()
                .fold(0.0f64, |m, v| m.max(v.abs()))
        };
        assert!(loud(0.0, 0.2) > 4.0 * loud(1.0, 1.2));
        assert!(loud(0.0, 1.3) < 4.0);
    }
}
