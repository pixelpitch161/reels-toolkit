//! The specials: PAPER DOLLS, DOWNSTAIRS and THE BIG SQUEEZE. Each begins on its first beat, `t0`; what is known of
//! it then is written from there, and what may still be broken off is written when it happens.

use bf_core::dmath;
use bf_core::event::Event;
use bf_sound::synth;
use bf_sound::traits::Played;
use bf_sound::voice::engine2::play::{Play, Register};

use super::when::{big, dolls, stairs};
use super::{A, B, Bent, C, D, Dip, E, Out, Plan, Voice, first, foley, seed_at, shaken, swelling, tone};

/// The falling fifths he dances to, a beat each: the bass, and three reeds that hardly move over it (semitones over
/// the song's tonic).
const FIFTHS: [(i32, [i32; 3]); 5] = [
    (C, [E - 12, 10 - 12, C]),
    (8, [8 - 12, A, C]),
    (B, [D - 12, 8 - 12, B]),
    (E, [E - 12, 11 - 12, B]),
    (A, [E - 12, A, C]),
];

/// The slow half of the song, a note a breath: the fifth note is not played. It is what bursts.
const SLOW: [i32; 4] = [E - 12, C - 12, D - 12, B - 12];

/// What falls for ever: so many notes to a beat, each as many of itself in octaves as there are here, the ones in the
/// middle the loudest.
const FALLS: f64 = 4.0;
const OCTAVES: i32 = 5;
const HEART: f64 = 64.0;
const WIDTH: f64 = 8.0;

/// Note `j` of what falls for ever: its reeds, and how much of each. A step of the scale lower each time, and never
/// lower.
pub(super) fn falls(tonic: i32, j: usize) -> [(i32, f64); OCTAVES as usize] {
    // (the scale from the fifth down)
    const DOWN: [i32; 7] = [7, 5, 3, 2, 0, -2, -4];
    let step = tonic + DOWN[j % 7];
    let lowest = 36 + (step - 36).rem_euclid(12);
    std::array::from_fn(|o| {
        let m = lowest + 12 * o as i32;
        let far = (f64::from(m) - HEART) / WIDTH;
        (m, dmath::exp(-0.5 * far * far))
    })
}

impl Plan<'_> {
    // ------------------------------------------------------------------------------------------------ PAPER DOLLS

    pub(super) fn dolls(&mut self, e: &Event, later: &[&Event]) -> Played {
        let (t, beat) = (e.t, self.beat);
        let seed = seed_at(t);
        match e.kind.as_str() {
            "accb_start" => {
                let t0 = self.on(e.f(3));
                let at = |b: f64| t0 + b * beat;
                // (it may find nobody, and it may be broken off)
                let nobody = (later.iter())
                    .find(|n| n.kind == "accb_clap" && n.i(5) != 1)
                    .map(|n| n.t);
                self.stop =
                    first(later, &["accb_off", "accc_start", "accd_start"]).min(nobody.unwrap_or(f64::INFINITY));
                // one leap, its arms wide open: the dominant, held till the clap
                let long = 0.92 * dolls::CLAP * beat;
                let opens = self.chord(
                    swelling(0.5, 1.0, tone(self.tonic + B, long, 0.8, Register::Musette)),
                    [E - 12, 11 - 12].map(|s| swelling(0.5, 1.0, tone(self.tonic + s, long, 0.8, Register::Two))),
                );
                self.cue("leap", t0, Out::Own, Voice::Reeds(opens, Bent::No), 1.1, self.pan);
                self.reed("oom", t0, tone(self.low(E), 0.6 * beat, 0.8, Register::Bass), 0.8);
                self.fx("leap", t0, foley::air(long, true, 1.1, seed), 0.6);
                // everybody else is quiet while they dance, but for the drums
                self.dip(Dip {
                    a: at(dolls::CLAP + 0.5),
                    z: at(dolls::STILL),
                    to: 0.14,
                    foe: 0.0,
                    drums: 0.8,
                    fx: 0.6,
                });
                self.dip(Dip::silence(at(dolls::STILL), at(dolls::SHUT)));
                for (j, (bass, three)) in FIFTHS.into_iter().enumerate() {
                    let b = dolls::PULL + j as f64;
                    self.reed(
                        "oom",
                        at(b),
                        tone(self.low(bass), 0.44 * beat, 0.9, Register::Bass),
                        1.05,
                    );
                    // (the last one falls on the last hop, and is cut off by the silence)
                    let (off, long) = if j < 4 { (0.5, 0.3) } else { (0.0, 0.2) };
                    let [x, y, z] = three.map(|s| tone(self.tonic + s, long * beat, 0.9, Register::Musette));
                    let pah = self.chord(z, [x, y]);
                    self.cue(
                        "pah",
                        at(b + off),
                        Out::Own,
                        Voice::Reeds(pah.clone(), Bent::No),
                        1.15,
                        self.pan,
                    );
                    // the row unfolds on a long one
                    if j == 0 {
                        let long = pah.into_iter().map(|(p, g)| {
                            let dur = 0.42 * beat;
                            (swelling(0.6, 1.0, Play { dur, ..p }), g)
                        });
                        let row = Voice::Reeds(long.collect(), Bent::No);
                        self.cue("row", at(b), Out::Own, row, 1.0, self.pan);
                    }
                }
            }
            "accb_clap" if e.i(5) == 1 => {
                self.fx("boards", t, foley::boards(1.05, seed), 1.8);
                self.fx("pleats", t + 0.03, foley::pleats(4, 0.15, true, seed + 7), 1.15);
                let long = 0.34 * beat;
                let clap = self.chord(
                    tone(self.tonic + A, long, 1.0, Register::Musette),
                    [C - 12, E - 12].map(|s| tone(self.tonic + s, long, 0.9, Register::Two)),
                );
                let at = self.on(t);
                self.cue("clap", at, Out::Own, Voice::Reeds(clap, Bent::No), 1.25, self.pan);
                self.reed("oom", at, tone(self.low(A), 0.3 * beat, 0.9, Register::Bass), 0.8);
                // it carries him to the middle
                let way = (dolls::PULL - dolls::CLAP - 0.35) * beat;
                self.fx(
                    "carries",
                    t + 0.35 * beat,
                    synth::whoosh(way, 260.0, 1100.0, true, seed),
                    0.4,
                );
            }
            "accb_pull" => {
                self.fx("row", t, foley::pleats(12, 0.42 * beat, false, seed), 1.4);
                self.fx("row", t, foley::air(0.45 * beat, true, 0.9, seed + 1), 0.55);
            }
            // the paper ones, on the beat, one side and the other
            "accb_kick" => {
                let side = if e.i(3) % 2 == 0 { -0.45 } else { 0.45 };
                for (j, pan) in [side, side * 0.4].into_iter().enumerate() {
                    let x = foley::paper(seed + 5 * j as u64);
                    self.cue("kick", t + 0.012 * j as f64, Out::Fx, Voice::Foley(x), 1.7, pan);
                }
            }
            // he joins in, half a beat late
            "accb_hop" => {
                let f = synth::mtof(f64::from(self.tonic + E + 24));
                let last = e.i(3) == 3;
                self.cue(
                    "hop",
                    t,
                    Out::Fx,
                    Voice::Foley(foley::tink(f, seed)),
                    if last { 1.0 } else { 0.8 },
                    0.0,
                );
            }
            "accb_pack" => {
                let wide = if e.i(3) == 0 { 0.6 } else { 0.35 };
                for (j, pan) in [-wide, wide].into_iter().enumerate() {
                    let x = foley::folded(seed + 7 * j as u64);
                    self.cue("pack", t + 0.03 * j as f64, Out::Fx, Voice::Foley(x), 1.3, pan);
                }
            }
            // (he stands very still, and so does everybody)
            "accb_shut" => {
                self.alone("shut", t, foley::boards(1.5, seed), 1.7, self.pan);
                self.alone("shut", t + 0.03, foley::pleats(4, 0.13, true, seed + 7), 0.8, self.pan);
                let long = 0.3 * beat;
                let clap = self.chord(
                    tone(self.tonic + A, long, 1.0, Register::Master),
                    [C - 12, E - 12, A - 12].map(|s| tone(self.tonic + s, long, 1.0, Register::Two)),
                );
                let at = self.on(t);
                self.cue("shut", at, Out::Alone, Voice::Reeds(clap, Bent::No), 1.3, self.pan);
            }
            "accb_throw" => {
                self.fx("throw", t, synth::whoosh(0.32, 400.0, 3000.0, true, seed), 0.6);
                self.fx("throw", t, foley::air(0.2, false, 0.8, seed + 1), 0.4);
            }
            _ => {}
        }
        Ok(())
    }

    // ------------------------------------------------------------------------------------------------ DOWNSTAIRS

    pub(super) fn stairs(&mut self, e: &Event, later: &[&Event]) -> Played {
        let (t, beat) = (e.t, self.beat);
        let seed = seed_at(t);
        match e.kind.as_str() {
            "accc_start" => {
                self.stop = first(later, &["accc_off", "accb_start", "accd_start"]);
                let t0 = self.on(e.f(3));
                let at = |b: f64| t0 + b * beat;
                // its bellows come down in four stairs, each a longer board than the last
                for j in 0..stairs::STEPS {
                    let b = 0.2 + 0.24 * j as f64;
                    let heft = 1.1 + 0.3 * j as f64;
                    self.fx("unfolds", at(b), foley::knock(heft, seed + j as u64), 1.1);
                    self.fx(
                        "unfolds",
                        at(b) - 0.05,
                        foley::pleats(3, 0.05, true, seed + 9 + j as u64),
                        0.7,
                    );
                }
                self.fx("unfolds", t0, foley::air(0.9 * beat, true, 1.3, seed), 0.6);
                self.reed("oom", t0, tone(self.low(A), 0.8 * beat, 0.8, Register::Bass), 0.75);
                let holds = tone(self.tonic + A, 0.9 * beat, 0.7, Register::Musette);
                self.reed("opens", t0, swelling(0.4, 1.0, holds), 0.75);
                self.dip(Dip {
                    a: at(stairs::TOP - 0.05),
                    z: at(stairs::UP),
                    to: 0.42,
                    foe: 0.1,
                    drums: 0.8,
                    fx: 0.8,
                });
            }
            "accc_top" => {
                let f = synth::mtof(f64::from(self.tonic + A + 24));
                self.fx("top", t, foley::tink(f, seed), 0.6);
            }
            // one fingertip
            "accc_tip" => self.fx("tip", t, foley::tick(seed), 1.5),
            // down a stair, down a note: he lands on it, and his other end comes over
            "accc_flop" => {
                let at = self.on(t);
                let i = (e.i(3).max(1) as usize - 1).min(2);
                let step = [E, D, C][i];
                let secs = 0.62 * beat;
                let own = self.chord(
                    swelling(1.0, 0.45, tone(self.tonic + step, secs, 0.9, Register::Musette)),
                    [swelling(
                        1.0,
                        0.45,
                        tone(self.tonic + step - 12, secs, 0.9, Register::Two),
                    )],
                );
                self.cue("flop", at, Out::Own, Voice::Reeds(own, Bent::No), 1.2, self.pan);
                self.fx("flop", t, foley::knock(1.5 + 0.2 * i as f64, seed), 1.4);
                self.fx(
                    "flop",
                    t + 0.3 * beat,
                    foley::pleats(6, 0.36 * beat, false, seed + 1),
                    1.0,
                );
            }
            // and the stairs start going up
            "accc_up" => {
                self.stop = first(later, &["accc_off", "accc_flat"]);
                let t0 = self.on(t);
                let secs = (stairs::FLAT - stairs::UP) * beat;
                self.dip(Dip {
                    a: t0,
                    z: t0 + secs,
                    to: 0.14,
                    foe: 0.0,
                    drums: 0.45,
                    fx: 0.5,
                });
                let rate = 2.0 / beat;
                self.fx("runs", t0, foley::escalator(secs, rate, seed), 0.75);
                // (it goes on from the last stair he came down)
                let n = (FALLS * (stairs::FLAT - stairs::UP) + 0.5) as usize;
                for j in 0..n {
                    let each = beat / FALLS;
                    let notes = falls(self.tonic, j + 3)
                        .into_iter()
                        .filter(|(_, g)| *g > 0.04)
                        .map(|(m, g)| (tone(m, 0.86 * each, 0.8, Register::One), g))
                        .collect();
                    let gain = if j % 2 == 0 { 1.25 } else { 1.05 };
                    let falls = Voice::Reeds(notes, Bent::No);
                    self.cue("falls", t0 + j as f64 * each, Out::Own, falls, gain, self.pan);
                }
            }
            "accc_tick" => self.fx("tick", t, foley::tick(seed), 0.9),
            // flat, and he slides
            "accc_flat" => {
                self.stop = first(later, &["accc_off"]);
                let t0 = self.on(t);
                let slide = (stairs::THROUGH - stairs::FLAT) * beat;
                self.dip(Dip {
                    a: t0,
                    z: t0 + (stairs::POST - stairs::FLAT) * beat,
                    to: 0.05,
                    foe: 0.0,
                    drums: 0.05,
                    fx: 0.25,
                });
                self.alone("flat", t, foley::pleats(5, 0.11, true, seed), 0.95, self.pan);
                self.alone("flat", t + 0.1, foley::knock(1.7, seed + 1), 0.7, self.pan);
                self.alone(
                    "slides",
                    t + 0.06,
                    synth::whoosh(slide + 0.1, 500.0, 2200.0, true, seed),
                    0.5,
                    self.pan,
                );
            }
            // its arms close: he was through already
            "accc_through" => {
                self.alone("through", t, foley::pat(seed), 0.75, self.pan);
                self.alone("through", t, foley::knock(0.8, seed + 1), 0.32, self.pan);
            }
            "accc_post" => {
                self.fx("post", t, foley::bonk(seed), 1.7);
                self.fx("post", t, foley::boom(1.0, seed + 1), 0.8);
                let at = self.on(t);
                let hit = self.chord(
                    swelling(1.0, 0.2, tone(self.tonic + A - 12, 0.8 * beat, 1.0, Register::Two)),
                    [swelling(
                        1.0,
                        0.2,
                        tone(self.tonic + E - 24, 0.8 * beat, 1.0, Register::Two),
                    )],
                );
                let coil = Bent::Coil {
                    semis: 1.5,
                    hz: 9.0,
                    tau: 0.2,
                };
                self.cue("post", at, Out::Own, Voice::Reeds(hit, coil), 1.0, self.pan);
            }
            _ => {}
        }
        Ok(())
    }

    // ------------------------------------------------------------------------------------------------ THE BIG SQUEEZE

    pub(super) fn big(&mut self, e: &Event, later: &[&Event]) -> Played {
        let (t, beat) = (e.t, self.beat);
        let seed = seed_at(t);
        match e.kind.as_str() {
            "accd_start" => {
                self.stop = first(later, &["accd_off", "acc_off", "acc_open"]);
                let t0 = self.on(e.f(3));
                let at = |b: f64| t0 + b * beat;
                // all its air runs out: what was a chord sinks and thins out to nothing
                let secs = (big::HANDS - 0.15) * beat;
                let low = [(A - 12, 1.0), (E - 24, 0.7), (C - 12, 0.6)];
                let last: Vec<(Play, f64)> = (low.into_iter())
                    .map(|(s, g)| (swelling(1.0, 0.0, tone(self.tonic + s, secs, 0.8, Register::Two)), g))
                    .collect();
                let sinks = Bent::Sinks {
                    semis: 5.0,
                    over: 0.9 * secs,
                };
                self.cue("last", t0, Out::Own, Voice::Reeds(last, sinks), 1.2, self.pan);
                self.alone("breath", t0, foley::air(secs, false, 2.0, seed), 0.8, 0.0);
                self.alone("breath", at(big::FLAT), foley::pat(seed + 1), 0.5, 0.0);
                self.dip(Dip {
                    a: t0,
                    z: at(big::FLAT),
                    to: 0.45,
                    foe: 0.2,
                    drums: 0.5,
                    fx: 0.6,
                });
                // you think that was it
                self.dip(Dip {
                    a: at(big::FLAT),
                    z: at(big::SHUT),
                    to: 0.05,
                    foe: 0.04,
                    drums: 0.04,
                    fx: 0.2,
                });
                self.dip(Dip::silence(at(big::SHUT), at(big::BURST)));
            }
            // two boards as tall as the phone
            "accd_hands" => {
                for (j, pan) in [-0.7, 0.7].into_iter().enumerate() {
                    let at = t + 0.07 * j as f64;
                    self.alone("hands", at, foley::boom(1.5, seed + j as u64), 1.0, pan);
                    self.alone("hands", at, foley::boards(1.9, seed + 5 + j as u64), 0.8, pan);
                }
                // the slow half of the song, a breath a note, until it is shut
                self.stop = first(later, &["accd_off", "acc_off", "accd_shut"]);
                let t0 = self.on(t) - big::HANDS * beat;
                let breaths = [
                    (big::SQUEEZES[0], big::OPENS[0], false),
                    (big::OPENS[0], big::SQUEEZES[1], true),
                    (big::SQUEEZES[1], big::OPENS[1], false),
                    (big::OPENS[1], big::SHUT, true),
                ];
                for (j, (a, z, pull)) in breaths.into_iter().enumerate() {
                    let (a, secs) = (t0 + a * beat, (z - a) * beat);
                    let step = SLOW[j];
                    let (from, to) = if pull { (0.7, 1.0) } else { (1.0, 0.85) };
                    let held = |s: i32, r: Register| swelling(from, to, tone(self.tonic + s, 1.02 * secs, 0.9, r));
                    // (the second squeeze is as far as it goes: all of it shakes)
                    let top = held(step, Register::Master);
                    let top = if j == 2 { shaken(top) } else { top };
                    let slow = self.chord(top, [held(step - 12, Register::Two), held(A - 24, Register::Two)]);
                    self.cue("slow", a, Out::Alone, Voice::Reeds(slow, Bent::No), 1.5, 0.0);
                    // the whole room is its bellows
                    for (i, pan) in [-0.8, 0.8].into_iter().enumerate() {
                        let x = foley::air(1.05 * secs, pull, 3.0, seed + 20 + (2 * j + i) as u64);
                        self.alone("room", a, x, if pull { 0.42 } else { 0.55 }, pan);
                    }
                    let folds = foley::pleats(if pull { 7 } else { 9 }, 0.6 * secs, !pull, seed + 40 + j as u64);
                    self.alone("video", a, folds, 0.6, 0.0);
                    // (a key goes down where a thumb is)
                    self.alone(
                        "key",
                        a,
                        foley::tick(seed + 50 + j as u64),
                        0.5,
                        if pull { -0.7 } else { 0.7 },
                    );
                }
            }
            // cut off
            "accd_shut" => {
                let t = self.on(t);
                self.alone("shut", t, foley::boards(2.4, seed), 1.7, 0.0);
                self.alone("shut", t, foley::boom(1.3, seed + 1), 0.9, 0.0);
            }
            // the packet rocks: left, right
            "accd_rock" => {
                let side = if e.i(3) == 0 { -0.3 } else { 0.3 };
                self.alone("rock", t, foley::creak(0.36 * beat, seed), 0.62, side);
            }
            "accd_click" => self.alone("click", t, foley::clasp(seed), 0.75, 0.0),
            // the note that was missing, in major
            "accd_burst" => {
                let long = 1.9 * beat;
                let up = |s: i32, r: Register| swelling(1.0, 0.55, tone(self.tonic + s, long, 1.0, r));
                let bursts = self.chord(
                    up(A, Register::Master),
                    [
                        up(4, Register::Musette),
                        up(E - 12, Register::Two),
                        up(4 - 12, Register::Two),
                        up(A - 12, Register::Two),
                        up(self.low(A) - self.tonic, Register::Bass),
                    ],
                );
                let at = self.on(t);
                self.cue("burst", at, Out::Alone, Voice::Reeds(bursts, Bent::No), 2.0, 0.0);
                self.alone("burst", t, foley::boom(1.7, seed), 1.0, 0.0);
                self.alone("burst", t, foley::boards(1.4, seed + 1), 0.9, 0.0);
                self.alone("burst", t, foley::pleats(14, 0.6, false, seed + 2), 0.8, 0.0);
                self.alone("burst", t, foley::air(0.8, false, 2.2, seed + 3), 0.7, 0.0);
            }
            _ => {}
        }
        Ok(())
    }
}
