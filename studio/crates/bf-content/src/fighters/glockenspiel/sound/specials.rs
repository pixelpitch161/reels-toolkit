//! How GLOCKENSPIEL's three specials sound (its part is `sound.rs`): MAGIC BELLS, JOUST and RING THE BELL, each a little scene
//! on the beat it starts on, its blows where the fight has them, the small things where the picture has them. A move that is
//! broken off stops playing there.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_core::py::round_nd;
use bf_core::rng::Generator;
use bf_sound::mix::Mix;
use bf_sound::music::MusicCtx;
use bf_sound::synth;
use bf_sound::traits::{Bed, Played, Sound};
use bf_sound::voice::engine2::play::Mallet;

use super::super::joust::{AGAIN, BEND, READY, SHATTER, SLAM, TURN};
use super::super::tower_run::{BARS, BELL_ON, CLIP, HANG, PASS, SMASH};
use super::{GlockenspielSound, LOW, Pen, pan_of, seed_at};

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

    /// When `kind` happens, `b` beats into it if it has not (the fight ends before it, or it is broken off).
    fn when(&self, pen: &Pen, kind: &str, b: f64) -> f64 {
        self.events
            .iter()
            .find(|e| e.kind == kind)
            .map_or(self.on(b), |e| pen.at(e.t))
    }
}

/// Every special in `mine`, its own events.
pub(super) fn play(pen: &mut Pen, bed: &dyn Bed, mine: &[&Event]) -> Played {
    let whole = pen.until;
    for (i, e) in mine.iter().enumerate() {
        let (stopped, scene): (&str, PlayScene) = match e.kind.as_str() {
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
        // (its last blow may fall on the very time the next thing starts)
        pen.until = rest.get(end).map_or(whole, |n| {
            let room = if n.kind == stopped { -0.02 } else { 0.012 };
            (n.t + room).min(whole)
        });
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

/// What leads into a blow stops this long before it, s: the blow lands in a hole.
const GAP: f64 = 0.04;

/// How a scene is played.
type PlayScene = fn(&mut Pen, &dyn Bed, &Scene) -> Played;

/// Its tune for the shoes: (step of the scale over the chord, sixteenths), four beats of a polka after Papageno's bells.
const DANCE: [(usize, u32); 9] = [(4, 2), (4, 2), (3, 2), (3, 2), (2, 1), (3, 1), (4, 2), (2, 1), (0, 3)];

/// MAGIC BELLS: three bells with a shoe's slap each, the clamp; a polka on the bars, a stamp and a low bell on every beat, the
/// heels between them, the soles hissing hotter each time; a roll that hangs in the air on the rope, the fall, a silence, and
/// the empty shoes: tap, tap, a creak of leather and a swing, and a real kick that sends the enemy off with a whistle.
fn magic_bells(pen: &mut Pen, bed: &dyn Bed, s: &Scene) -> Played {
    let foe = pan_of(s.start.f(7), s.start.f(8));
    let me = pan_of(s.start.f(5), s.start.f(6));
    // the bells, each with a big bell's hum under it
    let [r, third, fifth] = pen.triad(LOW, s.t0)?;
    for (j, m) in [r, third, fifth].into_iter().enumerate() {
        let t = s.on(0.5 * j as f64);
        // (they ring until the polka)
        pen.ring_for(m, 1.0, (2.0 - 0.5 * j as f64) * s.beat, t, 0.42, me)?;
        let hum = if t <= pen.until {
            synth::chime(f64::from(m - 24), 1.4)
        } else {
            Vec::new()
        };
        pen.fx(hum, t, 0.07, me);
        if j < 2 {
            // a shoe slaps down
            pen.fx(synth::thud(0.12, 240.0, 85.0, seed_at(t)), t, 0.20, foe);
            pen.fx(synth::hat(0.02, false), t, 0.05, foe);
        }
    }
    // the two of them trip up to the enemy
    for b in [0.76, 0.88] {
        pen.fx(synth::thud(0.05, 420.0, 180.0, 12), s.on(b), 0.08, foe);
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
                pen.fx(creak(0.55 * s.beat, 34.0, 60.0, seed), t + 0.05, 0.13, pan);
                // the other foot
                pen.fx(synth::thud(0.05, 420.0, 170.0, seed), t + 0.5 * s.beat, 0.08, pan);
                // and down
                let fall = 0.42 * s.beat;
                pen.fx(
                    synth::whoosh((fall - GAP).max(0.05), 300.0, 1900.0, false, seed),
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
                // the empty shoes hop down, and one swings back
                for (b, g) in [(0.5, 0.12), (0.54, 0.10)] {
                    pen.fx(synth::thud(0.07, 380.0, 140.0, seed + 3), t + b * s.beat, g, pan);
                }
                // (the leather creaks as it goes back, a third of a beat before the kick)
                let kick = s.when(pen, "gm_kick", 8.0);
                pen.fx(creak(0.14 * s.beat, 60.0, 90.0, seed), kick - 0.40 * s.beat, 0.12, pan);
                let swing = 0.22 * s.beat;
                pen.fx(
                    synth::whoosh((swing - 0.5 * GAP).max(0.05), 500.0, 2600.0, true, seed),
                    kick - swing,
                    0.22,
                    pan,
                );
            }
            // the toe meets the ball: a smack as hard as a drum, everything stands for four pictures, and off it goes
            "gm_kick" => {
                let (pan, way) = (pan_of(e.f(3), e.f(4)), pan_of(e.f(5), e.f(6)));
                pen.blow(t, 1.35, pan);
                pen.boom(bed, t, 0.45)?;
                pen.fx(synth::thud(0.045, 1500.0, 620.0, seed + 5), t, 0.75, pan);
                pen.fx(synth::thud(0.11, 720.0, 250.0, seed + 6), t, 0.75, pan);
                let [r, _, fifth] = pen.triad(LOW - 5, t)?;
                for (m, g) in [(r, 0.34), (fifth, 0.24), (r + 12, 0.26)] {
                    pen.ring_for(m, 1.0, 0.28 * s.beat, t, g, pan)?;
                }
                pen.steel(r, 0.28 * s.beat, t, 0.60, pan)?;
                let gone = t + KICK_STOP;
                let off = (pan + 1.6 * way).clamp(-0.8, 0.8);
                pen.fx(whistle(1750.0, 620.0, 0.60, seed), gone, 0.24, off);
                pen.fx(synth::whoosh(0.4, 400.0, 2200.0, false, seed + 7), gone, 0.20, off);
                // then they fall over, one after the other
                for (secs, g) in [(0.66, 0.09), (1.08, 0.07)] {
                    pen.fx(synth::thud(0.08, 330.0, 120.0, seed + 4), t + secs, g, pan);
                    pen.fx(synth::hat(0.015, false), t + secs + 0.03, 0.02, pan);
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// How long everything stands still as the shoe meets the enemy, s (as the engine has it).
const KICK_STOP: f64 = 0.07;

/// Something sent flying: a slide whistle, `from` to `to` Hz over `secs`, a breath of air in it.
fn whistle(from: f64, to: f64, secs: f64, seed: u64) -> Vec<f64> {
    let sr = bf_sound::SRF;
    let n = (secs.max(0.05) * sr) as usize;
    let air = synth::bp(&synth::noise(seed, n), 900.0, 2600.0, 2);
    let mut ph = 0.0;
    (0..n)
        .map(|i| {
            let (t, u) = (i as f64 / sr, i as f64 / n as f64);
            let f = from * dmath::pow(to / from, u * u) * (1.0 + 0.012 * dmath::sin(2.0 * PI * 9.0 * t));
            ph += 2.0 * PI * f / sr;
            let loud = (t / 0.012).min(1.0) * (1.0 - u);
            (dmath::sin(ph) + 0.12 * dmath::sin(2.0 * ph) + 0.25 * air[i]) * loud
        })
        .collect()
}

/// The polka, from the first stamp: its tune, and a music box's two notes off the beat.
fn dance(pen: &mut Pen, s: &Scene, pan: f64) -> Played {
    let mut at = 0;
    for (deg, len) in DANCE {
        let t = s.on(2.0 + f64::from(at) / 4.0);
        let m = pen.step(LOW, deg, t)?;
        let vel = if at % 4 == 0 { 0.9 } else { 0.72 };
        let secs = (f64::from(len) / 4.0 * 0.8 * s.beat).max(0.06);
        pen.stopped(m, vel, Mallet::Plastic, secs, t, 0.46, pan)?;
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
    (4, 1.75, 0.70),
];
/// The steps of the Glockenspiel's own horse as its clockwork runs down, slower and slower, and the tone of the chord it still
/// finds for each; its last tick; and when it sinks into the floor.
const RUNDOWN: [(f64, usize); 6] = [(8.25, 6), (8.52, 5), (8.83, 4), (9.18, 3), (9.58, 1), (10.05, 0)];
const LAST_TICK: f64 = 10.3;
const SINKS: (f64, f64) = (10.5, 11.0);
/// The steps of the one that lost its rider: straight out of the ring.
const BOLTS: [f64; 4] = [8.14, 8.39, 8.64, 8.89];

/// JOUST: the tower's low bell and a clockwork fanfare as two horses leap in and are rolled back, wound up like toys; hooves,
/// two strides a beat, a line that climbs into the first pass, and its clash; the clock ticking alone while they rear and
/// turn; the second ride, higher and closer, the lance groaning as it bends under a roll that swells; it shatters, and for a
/// moment nothing moves; splinters, the corner; the empty horse bolts, and the other trots on until its clockwork has run down.
fn joust_scene(pen: &mut Pen, bed: &dyn Bed, s: &Scene) -> Played {
    let way = s.start.f(5);
    // the riders' places: the Glockenspiel's, the enemy's the mirror image
    let side = |b: f64| way * along(b) * super::WIDE;
    let bell = synth::chime(f64::from(pen.root(48, s.t0)?), 2.6);
    pen.fx(bell, s.t0, 0.12, 0.0);
    for (i, b, len) in FANFARE {
        let t = s.on(b);
        let tones = pen.tones(LOW - 12, LOW + 12, t)?;
        let m = tones.get(i).copied().unwrap_or(LOW);
        pen.stopped(m, 0.9, Mallet::Plastic, len * s.beat, t, 0.30, 0.0)?;
        if m + 12 <= LOW + 15 {
            pen.stopped(m + 12, 0.7, Mallet::Plastic, len * s.beat, t, 0.15, 0.0)?;
        }
    }
    // the horses land under their riders, and roll back to their ends: the keys in their sides are wound, click by click
    for (b, ends) in [(0.72, -0.8), (0.84, -0.8)] {
        for (whose, f) in [(1.0, 175.0), (-1.0, 150.0)] {
            let pan = whose * way * ends * super::WIDE;
            pen.fx(synth::thud(0.12, f, 0.4 * f, 31), s.on(b), 0.14, pan);
        }
    }
    for j in 0..9 {
        let u = f64::from(j) / 9.0;
        let t = s.on(1.08 + 0.86 * u);
        pen.tick(LOW + j, t, 0.42 + 0.03 * f64::from(j), 0.1)?;
        let click = synth::thud(0.022, 700.0 + 50.0 * f64::from(j), 420.0, 60 + j as u64);
        pen.fx(click, t, 0.05, -0.1);
    }
    // the clock ticks alone while they rear and turn: tick, tock
    for j in 0..4 {
        let m = if j % 2 == 0 { LOW + 7 } else { LOW + 2 };
        pen.tick(m, s.on(TURN + 0.25 * f64::from(j)), 0.75, 0.0)?;
    }
    for whose in [1.0, -1.0] {
        let pan = whose * side(TURN);
        pen.fx(synth::thud(0.10, 150.0, 58.0, 33), s.on(4.84), 0.16, pan);
    }
    // the hooves, two strides a beat; the last ones dig in as the lances meet
    let mut stride = 0;
    for (from, to) in [(READY, TURN - 0.3), (AGAIN, BEND)] {
        let mut b = from + 0.25;
        while b < to {
            let hard = if from == AGAIN { 1.15 } else { 1.0 };
            hooves(pen, s, b, side(b), hard, stride);
            hooves(pen, s, b + 0.25, -side(b), 0.85 * hard, stride + 1);
            stride += 2;
            b += 0.5;
        }
    }
    // the first ride: up the chord in eighths; the second in eighths, then higher, in sixteenths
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
                pen.blow(t, 0.8, 0.0);
                pen.fx(synth::whoosh(0.4, 500.0, 2600.0, false, seed), t + 0.03, 0.12, 0.0);
            }
            // the lance is on them and bends: the wood groans higher and higher under a roll that swells
            "gj_bend" => {
                let secs = (SHATTER - BEND) * s.beat - GAP;
                let pan = side(BEND);
                pen.fx(creak(secs, 30.0, 140.0, seed), t, 0.40, pan);
                pen.fx(synth::whoosh(secs, 250.0, 1600.0, true, seed), t, 0.12, pan);
                let fifth = pen.triad(LOW, t)?[2];
                pen.roll(fifth, 1.0, 0.25, secs, t, 0.34, pan)?;
            }
            "gj_shatter" => {
                let pan = pan_of(e.f(3), e.f(4));
                let [r, third, fifth] = pen.triad(LOW - 5, t)?;
                // (the chord hangs in the air with everything else, to the slam)
                let hangs = (SLAM - SHATTER) * s.beat - 2.0 * GAP;
                for (j, m) in [r, third, fifth, r + 12].into_iter().enumerate() {
                    pen.ring_for(m, 1.0, hangs, t + 0.006 * j as f64, 0.27, pan)?;
                }
                pen.blow(t, 1.15, pan);
                pen.boom(bed, t, 0.4)?;
                pen.fx(synth::thud(0.07, 1300.0, 520.0, seed + 5), t, 0.22, pan);
                pen.fx(synth::crash(0.4), t + 0.01, 0.12, pan);
                // it all hangs in the air for a moment; then the splinters come down and the enemy flies
                splinters(pen, s, s.on(SHATTER + HELD), pan)?;
                let fly = (SLAM - SHATTER - HELD) * s.beat - GAP;
                pen.fx(
                    synth::whoosh(fly, 350.0, 2000.0, false, seed + 6),
                    s.on(SHATTER + HELD),
                    0.16,
                    1.5 * pan,
                );
            }
            "gj_slam" => {
                let pan = pan_of(e.f(3), e.f(4));
                pen.blow(t, 1.45, pan);
                pen.boom(bed, t, 0.55)?;
                pen.fx(synth::thud(0.5, 82.0, 30.0, seed + 7), t, 0.42, 0.5 * pan);
                pen.fx(synth::chime(f64::from(pen.root(43, t)?), 1.8), t, 0.34, pan);
                ride_off(pen, s, way * super::WIDE)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// After the slam: the enemy's horse bolts to the side it was riding to (`side`), the Glockenspiel's trots on the other way, a
/// note of its clockwork and a tick for every step, slower and slower, stops, and sinks into its slot.
fn ride_off(pen: &mut Pen, s: &Scene, side: f64) -> Played {
    for (j, b) in BOLTS.into_iter().enumerate() {
        let out = (0.4 + 0.45 * j as f64).min(1.5);
        hooves(pen, s, b, out * side, 1.35 - 0.28 * j as f64, 40 + j as u64);
    }
    let mut last = 8.0;
    for (j, (b, i)) in RUNDOWN.into_iter().enumerate() {
        let at = s.on(b);
        let soft = 1.0 - 0.09 * j as f64;
        let pan = -side * (0.15 + 0.09 * j as f64);
        let tones = pen.tones(LOW - 6, LOW + 14, at)?;
        let m = tones.get(i).copied().unwrap_or(LOW);
        pen.box_note(m, 0.75 * soft, at, 0.36 * soft, pan)?;
        pen.fx(synth::thud(0.09, 200.0, 72.0, 90 + j as u64), at, 0.17 * soft, pan);
        pen.fx(synth::thud(0.025, 760.0, 380.0, 96 + j as u64), at, 0.08 * soft, pan);
        // the escapement between the steps
        pen.tick(LOW + 5, s.on(0.5 * (last + b)), 0.40 * soft, pan)?;
        last = b;
    }
    let pan = -0.7 * side;
    pen.tick(LOW, s.on(LAST_TICK), 0.45, pan)?;
    // the slot takes it down, notch by notch
    let (from, to) = SINKS;
    for j in 0..5 {
        let t = s.on(from + (to - from) * f64::from(j) / 5.0);
        let f = 420.0 - 45.0 * f64::from(j);
        pen.fx(synth::thud(0.03, f, 0.5 * f, 110 + j as u64), t, 0.15, pan);
    }
    pen.fx(synth::thud(0.12, 190.0, 80.0, 116), s.on(to), 0.22, pan);
    Ok(())
}

/// How long everything stands still when the lance has burst, in beats (as the engine has it).
const HELD: f64 = 0.28;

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
    let mut at = 0.0;
    for (j, m) in falling.into_iter().enumerate() {
        let aside = (pan + draw.uniform(-0.5, 0.5)).clamp(-0.8, 0.8);
        pen.box_note(m, 0.55 - 0.03 * j as f64, t + at, 0.12, aside)?;
        at += (0.05 + 0.012 * j as f64) * (0.8 + 0.4 * draw.random()) * s.beat / 0.43;
    }
    Ok(())
}

/// When the bell lands on the enemy, and when both land on the floor, in beats (as the engine has it; used where the fight has
/// not got that far).
const DING: f64 = 6.0;
const CRATER: f64 = 7.0;

/// The tower's scale: a note for each of its bars, from the root of the chord its bell will ring in.
fn scale(pen: &Pen, s: &Scene) -> Result<[i32; BARS], bf_sound::MusicError> {
    let ding = s.when(pen, "gh_ding", DING);
    let mut notes = [0; BARS];
    for (deg, n) in notes.iter_mut().enumerate() {
        *n = pen.step(LOW - 3, deg, ding)?;
    }
    notes[BARS - 1] = notes[0] + 12;
    Ok(notes)
}

/// RING THE BELL: the see-saw's scoop, the tower's bars rattling into their place, the shortest first; the hops up the stick,
/// and the bell that lands on its hook and topples the climber; the hammer; a scale of seven notes as the enemy flies past
/// the bars, slower and slower; then nothing, the band gone too ([`hush`]); one polite tap on the lowest bar, and a run of seven
/// notes up the bars, a beat long; and the eighth, the bell on its head, the biggest note it has, ringing alone over the fall. A
/// crater with the bell over it, the enemy knocking inside; the tower comes down in a falling scale; the bell bursts.
fn ring_the_bell(pen: &mut Pen, bed: &dyn Bed, s: &Scene) -> Played {
    let me = pan_of(s.start.f(6), s.start.f(7));
    let foot = pan_of(s.start.f(10), s.start.f(11));
    let plate = pan_of(s.start.f(12), s.start.f(13));
    let notes = scale(pen, s)?;
    // the scoop, the bars running up their rails into place, the clip
    pen.fx(synth::thud(0.16, 260.0, 90.0, 3), s.t0, 0.24, plate);
    pen.fx(synth::whoosh(0.8 * s.beat, 300.0, 1500.0, true, 4), s.t0, 0.07, plate);
    for (j, m) in notes.into_iter().rev().enumerate() {
        let t = s.on(0.31 + 0.085 * j as f64);
        pen.box_note(m, 0.55, t, 0.22, foot)?;
        pen.fx(synth::thud(0.035, 700.0, 340.0, 20 + j as u64), t, 0.08, foot);
    }
    pen.fx(synth::thud(0.10, 480.0, 180.0, 5), s.on(CLIP), 0.24, plate);
    pen.fx(synth::hat(0.05, false), s.on(CLIP), 0.08, plate);
    // the hops up the stick, a step higher each and none too sure
    for (b, deg) in [(1.24, 0), (1.33, 2), (1.43, 1), (1.52, 3)] {
        pen.stopped(notes[deg], 0.55, Mallet::Rubber, 0.08 * s.beat, s.on(b), 0.28, me)?;
    }
    // the bell lands on its hook, and over it goes
    let hook = s.on(BELL_ON);
    if hook <= pen.until {
        pen.fx(synth::chime(f64::from(notes[0] - 12), 0.7), hook, 0.09, foot);
    }
    pen.fx(synth::thud(0.12, 210.0, 80.0, 7), hook, 0.18, foot);
    let topple = 0.30 * s.beat;
    pen.fx(
        synth::whoosh((topple - GAP).max(0.05), 350.0, 1700.0, false, 6),
        s.on(SMASH) - topple,
        0.12,
        0.5 * me,
    );
    for e in s.events {
        let t = pen.at(e.t);
        let seed = seed_at(t);
        match e.kind.as_str() {
            // it is the hammer; the enemy goes up past the bars, each struck a little softer, none ringing into the silence
            "gh_smash" => {
                pen.blow(t, 1.25, 0.5 * plate);
                pen.boom(bed, t, 0.5)?;
                pen.dead(notes[0] - 12, 1.0, Mallet::Brass, t, 0.44, 0.5 * plate)?;
                pen.fx(
                    synth::whoosh(1.1 * s.beat, 400.0, 2200.0, true, seed),
                    t + 0.02,
                    0.12,
                    foot,
                );
                for (j, b) in PASS.into_iter().enumerate() {
                    let vel = 0.92 - 0.05 * j as f64;
                    let long = (HANG + 0.1 - b).clamp(0.55, 1.1);
                    pen.ring_for(notes[j], vel, long * s.beat, s.on(b), 0.40, foot)?;
                }
            }
            // in the silence: one polite tap, and the notes climb the bars, one every eighth of the beat, louder and louder
            "gh_tap" => {
                pen.ring_for(notes[0], 0.5, 0.45 * s.beat, t, 0.40, foot)?;
                let step = (s.when(pen, "gh_ding", DING) - t) / 8.0;
                for (j, m) in notes.into_iter().enumerate().take(BARS - 1) {
                    let u = j as f64 / 6.0;
                    let at = t + step * (j as f64 + 1.0);
                    let (vel, gain) = (0.35 + 0.45 * u, 0.24 + 0.16 * u);
                    pen.ring_for(m, vel, 2.2 * step, at, gain, foot)?;
                }
            }
            // the bell on its head: the note that was missing. It rings until both of them are down
            "gh_ding" => {
                let fall = s.when(pen, "gh_crater", CRATER) - t;
                pen.ring_for(notes[7], 1.0, fall, t, 0.62, plate)?;
                pen.ring_for(notes[7] - 12, 1.0, fall, t, 0.42, plate)?;
                pen.steel(notes[7], fall, t, 0.70, 0.6 * plate)?;
                pen.fx(great_bell(f64::from(notes[7] - 12), fall), t, 0.78, 0.6 * plate);
                pen.fx(synth::thud(0.12, 420.0, 140.0, seed), t, 0.34, plate);
                pen.fx(synth::thud(0.30, 130.0, 52.0, seed + 1), t, 0.34, 0.5 * plate);
                pen.fx(
                    synth::whoosh((0.6 * fall - GAP).max(0.05), 300.0, 2000.0, false, seed),
                    t + 0.4 * fall,
                    0.15,
                    plate,
                );
            }
            // all the way down, the bell over it
            "gh_crater" => {
                pen.blow(t, 1.6, plate);
                pen.boom(bed, t, 0.7)?;
                pen.fx(synth::thud(0.9, 74.0, 27.0, seed + 7), t, 0.62, 0.5 * plate);
                pen.fx(synth::chime(f64::from(notes[0] - 24), 2.2), t, 0.40, plate);
                pen.fx(synth::thud(0.34, 190.0, 70.0, seed + 6), t, 0.85, plate);
                pen.fx(synth::crash(0.6), t + 0.005, 0.22, plate);
                pen.ring_for(notes[0] - 12, 1.0, 2.0 * s.beat, t, 0.40, plate)?;
                pen.steel(notes[0] - 12, 0.9 * s.beat, t, 0.90, plate)?;
                // the tower comes down: its scale, falling faster than it rose, each bar with a clatter
                for (j, m) in notes.into_iter().rev().enumerate() {
                    let at = t + (0.15 + 0.1 * j as f64) * s.beat;
                    let aside = foot * (1.0 - 0.28 * j as f64);
                    pen.ring_for(m, 0.75, 0.8 * s.beat, at, 0.28, aside)?;
                    pen.fx(synth::thud(0.05, 420.0, 170.0, seed + 8 + j as u64), at, 0.09, aside);
                }
                // the enemy knocks from inside, harder and harder
                for (b, g) in [(0.42, 0.10), (0.60, 0.13), (0.75, 0.17), (0.87, 0.21)] {
                    let at = t + b * s.beat;
                    pen.fx(synth::thud(0.09, 230.0, 105.0, seed + 20), at, g, plate);
                    pen.fx(cracked(f64::from(notes[0] - 17), 0.22, seed + 21), at, 0.5 * g, plate);
                }
            }
            // the bell bursts: a cracked low clang, the whole chord, and its shards
            "gh_burst" => {
                pen.blow(t, 1.3, plate);
                pen.boom(bed, t, 0.55)?;
                pen.fx(cracked(f64::from(notes[0] - 24), 1.3, seed), t, 0.42, plate);
                let [r, third, fifth] = pen.triad(LOW - 5, t)?;
                for (j, m) in [r, third, fifth, r + 12].into_iter().enumerate() {
                    pen.ring(m, 1.0, Mallet::Brass, t + 0.005 * j as f64, 0.24, plate)?;
                }
                pen.fx(synth::crash(0.6), t + 0.01, 0.12, plate);
                splinters(pen, s, t + 0.10, plate)?;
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

/// The golden bell of the tower, note `m`, for `secs`: its hum an octave under it, its octaves and the upper ones a cast bell
/// has, each dying sooner the higher it is.
fn great_bell(m: f64, secs: f64) -> Vec<f64> {
    let sr = bf_sound::SRF;
    let f0 = synth::mtof(m);
    let ways: [(f64, f64, f64); 6] = [
        (0.5, 0.55, 1.5),
        (1.0, 0.70, 1.1),
        (1.003, 0.25, 1.0),
        (2.0, 0.45, 0.7),
        (3.01, 0.16, 0.35),
        (4.2, 0.10, 0.15),
    ];
    let n = (secs.max(0.1) * sr) as usize;
    let long = n as f64 / sr;
    (0..n)
        .map(|i| {
            let t = i as f64 / sr;
            let x: f64 = ways
                .iter()
                .map(|(k, a, d)| a * dmath::sin(2.0 * PI * k * f0 * t) * dmath::exp(-t / d))
                .sum();
            x * (t / 0.001).min(1.0) * ((long - t) / 0.03).min(1.0)
        })
        .collect()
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

/// How far the band goes down in RING THE BELL's silence, over how long, s; and how far it still is while the bell rings over
/// the fall.
const HUSH: f64 = 0.02;
const DOWN: f64 = 0.16;
const UNDER: f64 = 0.25;

/// A silence: from where the enemy hangs to where the bell lands on it, and on to where they both land; or to where the move is
/// broken off, or the fight ends.
#[derive(Clone, Copy, Debug)]
struct Quiet {
    from: f64,
    ding: f64,
    to: f64,
}

/// Its silences.
fn silences(part: &GlockenspielSound, ctx: &MusicCtx) -> Vec<Quiet> {
    let mine = part.mine(ctx);
    let mut out = Vec::new();
    for (i, e) in mine.iter().enumerate() {
        if e.kind == "gh_hang" {
            let next = |kinds: [&str; 3]| {
                mine[i + 1..]
                    .iter()
                    .find(|n| kinds.contains(&n.kind.as_str()))
                    .map_or(ctx.show.t_ko, |n| n.t)
                    .min(ctx.show.t_ko)
                    - 0.004
            };
            out.push(Quiet {
                from: e.t,
                ding: next(["gh_ding", "gh_break", "gh_end"]),
                to: next(["gh_crater", "gh_break", "gh_end"]),
            });
        }
    }
    out
}

/// The gain the band has at `t` around a silence: down over [`DOWN`], a little of it back with the bell, all of it at once with
/// the crash.
fn hush_gain(t: f64, q: &Quiet) -> f64 {
    if t < q.from || t >= q.to.max(q.ding) {
        1.0
    } else if t < q.ding {
        1.0 - (1.0 - HUSH) * ((t - q.from) / DOWN).min(1.0)
    } else {
        UNDER
    }
}

/// RING THE BELL's silence: every bus but its own falls away while the enemy hangs there, and stays low under the bell's ring
/// (the blows on `fx` are heard in full again). (After every part has played.)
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
        for q in &quiet {
            let to = if name == "fx" { q.ding } else { q.to.max(q.ding) };
            let (i0, i1) = ((q.from * sr) as usize, ((to * sr) as usize).min(bus.len()));
            for (i, f) in bus.iter_mut().enumerate().take(i1).skip(i0) {
                let g = hush_gain(i as f64 / sr, q);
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
    fn the_silence_lets_the_bell_ring_and_ends_with_the_crash() {
        let q = Quiet {
            from: 1.0,
            ding: 2.0,
            to: 2.5,
        };
        assert_eq!(hush_gain(0.99, &q), 1.0);
        assert!((hush_gain(1.5, &q) - HUSH).abs() < 1e-12);
        assert_eq!(hush_gain(2.0, &q), UNDER);
        assert_eq!(hush_gain(2.5, &q), 1.0);
        // broken off before the bell: the band is back at once
        let q = Quiet {
            ding: 1.4,
            to: 1.4,
            ..q
        };
        assert_eq!(hush_gain(1.41, &q), 1.0);
    }

    #[test]
    fn the_clockwork_runs_down_and_stops() {
        let gaps: Vec<f64> = RUNDOWN.windows(2).map(|w| w[1].0 - w[0].0).collect();
        assert!(gaps.windows(2).all(|w| w[1] > w[0]), "{gaps:?}");
        assert!(RUNDOWN[0].0 > SLAM && LAST_TICK > RUNDOWN[5].0 && SINKS.0 > LAST_TICK && SINKS.1 > SINKS.0);
    }

    #[test]
    fn a_bell_and_a_whistle_die_away() {
        for x in [great_bell(74.0, 0.43), whistle(1750.0, 620.0, 0.55, 3)] {
            assert!(x.iter().all(|v| v.is_finite() && v.abs() < 3.0));
            assert!(x[x.len() - 1].abs() < 0.01);
            assert!(x[0].abs() < 0.01);
        }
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
