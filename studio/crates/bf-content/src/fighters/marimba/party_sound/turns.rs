//! YOUR TURN and GRANDMA'S TURN.

use bf_core::event::Event;
use bf_core::harmony::HarmonyError;
use bf_sound::synth::mtof;
use bf_sound::voice::engine2::play::{Mallet, Play};

use super::{BREATH, HELD, HELD_LONG, Plan, dead, first, foley, hard, int, num, over_by, roll, seed_at, shaft, tone};

/// The little hop comes this much of a beat before the big one.
const DA: f64 = 1.0 / 3.0;

/// Whether `t` is a time after `a` that can be meant (a number that is missing reads as 0).
fn soon(t: f64, a: f64) -> bool {
    t > a && t < a + 8.0
}

impl Plan<'_> {
    pub(super) fn your_turn(&mut self, e: &Event, later: &[&Event]) -> Result<(), HarmonyError> {
        let (t, beat) = (self.on(e.t), self.beat);
        let seed = seed_at(e.t);
        match e.kind.as_str() {
            // the bandana comes off: up the bars, and two eyes
            "mba_start" => {
                self.hands = self.hands.max(2);
                self.fx("bandana", t, foley::cloth(0.35 * beat, seed), 0.3);
                self.gliss("bandana", t, 60, 79, 0.3 * beat, 0.5)?;
                for j in 0..2 {
                    let at = t + (0.36 + 0.14 * f64::from(j)) * beat;
                    let m = self.tunes.tone(at, 0, 84)?;
                    self.bar("blink", at, shaft(m, 0.9), 0.5);
                }
            }
            "mba_throw" => {
                let there = num(e, 5);
                let secs = if soon(there, e.t) { there - e.t } else { beat };
                self.fx("bandana", e.t, foley::cloth(secs.min(1.2), seed), 0.42);
            }
            "mba_wrap" => {
                self.fx("wrap", t, foley::wrap(seed), 1.4);
                if int(e, 5) == 1 {
                    // (blindfolded, it has little to say)
                    let z = first(later, &["mba_bonk", "mba_end"]).map_or(t + 2.0 * beat, |n| n.t);
                    self.room(t, z.min(over_by(later)), 1.0, 0.45);
                    // it is spun: up and down the bars, slower and slower
                    let mut at = t;
                    for (secs, a, b) in [(0.2, 60, 79), (0.27, 79, 60), (0.38, 60, 76)] {
                        self.gliss("spun", at, a, b, secs * beat, 0.55)?;
                        at += secs * beat;
                    }
                } else {
                    let m = self.tunes.near(t, 55)?;
                    self.bar("wrap", t, dead(m, 0.8), 0.6);
                }
            }
            "mba_give" => {
                let there = num(e, 7);
                if soon(there, e.t) {
                    self.air(there, (there - e.t).min(0.6), 1500.0, 0.26);
                    let at = self.on(there);
                    self.fx("given", at, foley::stamp(true, seed), 1.0);
                    let m = self.tunes.near(at, 55)?;
                    self.bar("given", at, dead(m, 0.6), 0.5);
                }
            }
            // da-DUM: a little hop and a big one, all innocence
            "mba_tap" => {
                let (da, dum) = self.tunes.da_dum(t, int(e, 3) >= 3)?;
                let before = t - DA * beat;
                for (what, at, m, big, gain) in [("da", before, da, false, 0.62), ("dum", t, dum, true, 0.9)] {
                    let secs = if big { 0.5 } else { 0.25 } * beat;
                    self.bar(what, at, tone(m, secs, if big { 0.9 } else { 0.7 }), gain);
                    self.bar(what, at, tone(m - 12, secs, 0.7), 0.6 * gain);
                    self.fx(
                        what,
                        at,
                        foley::stamp(big, seed + u64::from(big)),
                        if big { 1.1 } else { 0.85 },
                    );
                }
            }
            "mba_wind" => {
                let lands = num(e, 3);
                if soon(lands, e.t) {
                    self.air(lands, (lands - e.t).min(0.5 * beat), 1500.0, 0.24);
                }
            }
            // the first clap: the enemy whacks the post
            "mba_post" => {
                self.breath(t, HELD, 0.8 * BREATH);
                self.breath(t + 0.5 * beat, HELD, 0.5 * beat);
                let (a, b) = self.claps(t)?;
                self.bars("clap", t, &[a, b], |m| hard(m, 0.4 * beat), 1.2);
                self.fx("clap", t, foley::whack(0.85, seed), 1.3);
                self.fx("clap", t, foley::boing(mtof(f64::from(a)), 0.45 * beat, seed + 1), 0.4);
            }
            // and the second: itself
            "mba_face" => {
                let (a, b) = self.claps(t)?;
                let low = self.tunes.under(t, a)?;
                self.bars("clap", t, &[low, a, b - 12], |m| hard(m, 0.8 * beat), 1.35);
                self.thwock(t, 1.05, 1.7);
            }
            // round it goes, and nothing; and nobody claps
            "mba_swing" => {
                let lands = num(e, 4);
                if soon(lands, e.t) {
                    let z = self.on(lands);
                    self.air(t + 0.2 * beat, 0.4 * beat, 2000.0, 0.4);
                    self.breath(z, HELD_LONG, (z - t - 0.1 * beat).clamp(0.2, BREATH));
                    self.fx("round", z - 0.8 * beat, foley::swing(0.8 * beat, seed), 0.3);
                }
            }
            // from behind
            "mba_bonk" => {
                let low = self.tunes.root(t, 43)?;
                let chord = [low, self.tunes.tone(t, 2, low)?, low + 12, low + 24];
                self.bars("bonk", t, &chord, |m| hard(m, beat), 1.5);
                self.fx("bonk", t, foley::whack(1.35, seed), 1.9);
                self.fx("bonk", t, foley::bonk(seed), 0.8);
            }
            // the post has the mallet now, and leans back
            "mba_bend" => {
                let goes = num(e, 4);
                let secs = if soon(goes, e.t) { goes - e.t } else { beat };
                self.fx("bends", t, foley::creak(secs.min(2.0), 1.1, seed), 0.55);
                let low = self.tunes.root(t, 43)?;
                for m in [low, low + 1] {
                    self.bar("bends", t, roll(m, secs.min(2.0), 0.7, 0.2, 1.0), 0.4);
                }
            }
            "mba_spring" => {
                let low = self.tunes.root(t, 43)?;
                self.fx("springs", t, foley::boing(mtof(f64::from(low)), 1.4 * beat, seed), 1.2);
                let hits = num(e, 5);
                let at = if soon(hits, e.t) { self.on(hits) } else { return Ok(()) };
                if at < over_by(later) + 1e-6 {
                    self.breath(at, HELD_LONG, 0.9 * BREATH);
                    self.gliss("springs", t, 55, 79, (at - t).max(0.05), 0.55)?;
                    let chord = [low, self.tunes.tone(at, 2, low)?, low + 24];
                    self.bars("bonk", at, &chord, |m| hard(m, beat), 1.4);
                    self.thwock(at, 1.1, 1.8);
                }
            }
            "mba_home" => {
                let there = num(e, 5);
                if soon(there, e.t) {
                    self.air(there, (there - e.t).min(0.6), 1700.0, 0.24);
                    self.fx("home", self.on(there), foley::pat(seed), 0.8);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Two hands in the middle of the instrument: the claps the da-DUM has been asking for.
    fn claps(&self, t: f64) -> Result<(i32, i32), HarmonyError> {
        let low = self.tunes.near(t, 55)?;
        Ok((low, self.tunes.over(t, low + 3)?))
    }

    // ---------------------------------------------------------------- GRANDMA'S TURN

    /// The band is out from `t` on: until the enemy crashes into the corner, or the slipper lands, or whatever ends it.
    fn quiet(&mut self, t: f64, later: &[&Event]) {
        if self.silent(t) {
            return;
        }
        let z = first(later, &["mbb_crash", "mbb_slap"]).map_or(t + 9.5 * self.beat, |n| self.on(n.t));
        self.silence(t, z.min(over_by(later)));
    }

    /// Slow chord `j` of the four, rolled very softly for `secs`.
    fn lament(&mut self, j: usize, t: f64, secs: f64) {
        let chord = self.tunes.lament()[j % 4];
        for m in chord {
            let play = Play {
                together: 4,
                ..roll(m, secs, 0.5, 0.55, 1.0)
            };
            self.bar("lament", t, play, 0.8);
        }
    }

    /// Slippers from `a` to `z`, two steps a beat.
    fn slippers(&mut self, a: f64, z: f64, gain: f64) {
        let every = 0.5 * self.beat;
        let n = (((z - a) / every).round() as usize).clamp(1, 12);
        for j in 0..n {
            let at = a + j as f64 * every;
            let side = if j % 2 == 0 { -0.12 } else { 0.12 };
            self.fx_at("slippers", at, foley::shuffle(0.17, seed_at(at)), gain, side);
        }
    }

    pub(super) fn grandma(&mut self, e: &Event, later: &[&Event]) -> Result<(), HarmonyError> {
        let (t, beat) = (self.on(e.t), self.beat);
        let seed = seed_at(e.t);
        match e.kind.as_str() {
            "mbb_start" => {
                self.hands = 3;
                self.fx("beam", t, foley::creak(0.45 * beat, 0.3, seed), 0.36);
                self.fx("beam", t + 0.4 * beat, foley::stamp(true, seed), 0.9);
                let whiff = first(later, &["mbb_whiff"]).map_or(t + 2.0 * beat, |n| self.on(n.t));
                if whiff <= over_by(later) {
                    self.line_into_nothing(whiff, later)?;
                }
            }
            "mbb_lock" => self.fx("loop", t, foley::creak(0.16, 0.5, seed), 0.3),
            "mbb_caught" => {
                self.fx("caught", t, foley::zip(0.32 * beat, true, seed), 0.55);
                self.fx("caught", t, foley::pat(seed), 0.9);
                self.fx(
                    "caught",
                    t + 0.32 * beat,
                    foley::creak(0.5 * beat, -0.3, seed + 1),
                    0.35,
                );
            }
            "mbb_empty" => {
                self.fx("empty", t, foley::zip(0.32 * beat, true, seed), 0.55);
                self.fx("empty", t + 0.36 * beat, foley::tik(seed), 0.7);
            }
            // its biggest swing, and somebody pulls the rope
            "mbb_whiff" => {
                self.fx("swings", t - 0.6 * beat, foley::swing(0.62 * beat, seed), 0.9);
                // (from here on everything is heard alone, what it has hit instead too)
                self.quiet(t, later);
                self.air(t + 0.28, 0.28, 2600.0, 0.4);
                self.fx("up", t, foley::zip(0.3 * beat, true, seed + 1), 0.45);
                self.gliss("up", t, 72, 96, 0.22 * beat, 0.4)?;
            }
            "mbb_in" => {
                self.quiet(t, later);
                let there = num(e, 7);
                let z = if soon(there, e.t) {
                    self.on(there)
                } else {
                    t + 2.0 * beat
                };
                self.slippers(t, z, 0.36);
                // a chord a beat, until she stops
                let stops = first(later, &["mbb_bag", "mbb_look"]).map_or(z, |n| self.on(n.t));
                for j in 0..2 {
                    let at = t + j as f64 * beat;
                    if at < stops - 0.5 * beat {
                        self.lament(j, at, 0.96 * beat);
                    }
                }
            }
            "mbb_bag" => {
                self.quiet(t, later);
                self.fx("bag", t, foley::clasp(seed), 0.9);
                self.lament(2, t, 0.96 * beat);
            }
            // the last of the four lasts until she stands still
            "mbb_take" => {
                self.quiet(t, later);
                self.fx("takes", t, foley::pat(seed), 0.7);
                let waits = first(later, &["mbb_waits"]).map_or(t + 2.0 * beat, |n| self.on(n.t));
                let secs = (waits.min(over_by(later)) - t).clamp(0.3, 3.0 * beat);
                self.lament(3, t, 0.97 * secs);
                self.damp("lament", t + secs);
            }
            "mbb_shoulder" => self.fx("turns", t, foley::shuffle(0.2, seed), 0.3),
            // nothing at all. Only the camera
            "mbb_waits" => {
                self.quiet(t, later);
                let z = first(later, &["mbb_bonk"]).map_or(t + beat, |n| self.on(n.t));
                self.nothing(t, z.min(over_by(later)));
                for j in 0..2u64 {
                    let at = t + (0.25 + 0.25 * j as f64) * beat;
                    self.fx_at("films", at, foley::click(seed + j), 0.5, -0.45);
                }
            }
            "mbb_bonk" => {
                let answer = self.tunes.answer();
                let play = |m: i32| Play {
                    accent: 1.0,
                    ..hard(m, 1.4 * beat)
                };
                self.bars("bonk", t, &answer, play, 1.35);
                self.fx("bonk", t, foley::bonk(seed), 2.3);
                self.fx("bonk", t, foley::whack(1.5, seed + 1), 1.3);
                // all its cones fly off, one after the other
                for j in 0..int(e, 5).clamp(0, 5) {
                    let x = foley::pop(seed + 2 + j as u64);
                    let side = 0.35 * (j as f64 - 2.0);
                    self.fx_at("cones", t + 0.07 + 0.045 * j as f64, x, 0.7, side);
                }
            }
            // twice round the beam
            "mbb_round" => {
                let round = num(e, 4);
                let z = if soon(round, e.t) { round } else { e.t + 0.5 * beat };
                let half = 0.5 * (z - e.t);
                self.gliss("round", e.t, 60, 91, half, 0.5)?;
                self.gliss("round", e.t + half, 91, 60, half, 0.5)?;
                self.fx("round", z, foley::tink(0.4 * (int(e, 3) % 2) as f64), 0.35);
                self.air(z, 0.8 * (z - e.t), 2400.0, 0.4);
            }
            "mbb_snap" => {
                self.fx("snap", t, foley::snap(seed), 1.3);
                let lands = num(e, 7);
                if soon(lands, e.t) {
                    self.air(lands, (lands - e.t).min(0.5), 2600.0, 0.4);
                }
            }
            // and the band is back
            "mbb_crash" => {
                self.fx("crash", t, foley::crash(1.1, seed), 2.0);
                let low = self.tunes.root(t, 40)?;
                let chord = [
                    low,
                    self.tunes.tone(t, 2, low)?,
                    low + 12,
                    self.tunes.tone(t, 1, low + 12)?,
                ];
                self.bars("crash", t, &chord, |m| hard(m, beat), 1.0);
            }
            "mbb_back" => self.fx("given", t, foley::stamp(true, seed), 0.8),
            // one sweet
            "mbb_one" => {
                self.fx("one", t, foley::wrapper(0.22, seed), 0.7);
                self.tiny(t, 0.8);
            }
            "mbb_out" => {
                let gone = num(e, 7);
                let z = if soon(gone, e.t) { gone } else { t + 3.0 * beat };
                self.slippers(t, z, 0.3);
            }
            // (she looks at the empty loop for a whole beat: there is nothing to hear)
            "mbb_look" => self.quiet(t, later),
            "mbb_shoe" => {
                self.quiet(t, later);
                self.fx("shoe", t, foley::squeak(0.13, 520.0, 700.0, seed), 0.22);
                self.fx("shoe", t + 0.15, foley::shuffle(0.12, seed), 0.35);
            }
            "mbb_throw" => self.slipper(t, later)?,
            "mbb_slap" => {
                self.fx("slap", t, foley::slap(seed), 2.0);
                let answer = self.tunes.answer();
                let flat = |m: i32| Play {
                    accent: 1.0,
                    ..hard(m, 0.5 * beat)
                };
                self.bars("slap", t, &answer, flat, 1.3);
            }
            _ => {}
        }
        Ok(())
    }

    /// It flies round corners, and does not hurry: two bars beside each other, by turns, and nearer and nearer.
    fn slipper(&mut self, t: f64, later: &[&Event]) -> Result<(), HarmonyError> {
        self.quiet(t, later);
        let beat = self.beat;
        let lands = first(later, &["mbb_slap"]).map_or(t + 4.0 * beat, |n| self.on(n.t));
        let z = lands.min(over_by(later));
        self.air(t + 0.08, 0.16, 1600.0, 0.35);
        // (the fifth of the key and the bar over it)
        let low = self.tunes.lament()[3][2] + 12;
        let mut at = t + 0.5 * beat;
        let mut j = 0;
        while at < z - 0.1 * beat && j < 64 {
            let u = ((at - t) / (lands - t).max(beat)).clamp(0.0, 1.0);
            let m = low + j % 2;
            self.bar("nears", at, tone(m, 0.16, 0.5 + 0.4 * u), 0.28 + 0.42 * u);
            self.bar("nears", at, tone(m - 12, 0.16, 0.5 + 0.4 * u), 0.2 + 0.3 * u);
            let f = mtof(f64::from(m)) * 2.0;
            self.fx(
                "nears",
                at,
                foley::squeak(0.1, f, 1.25 * f, seed_at(at)),
                0.07 + 0.13 * u,
            );
            // twice as fast for the last beat
            at += if lands - at > 1.01 * beat { 0.5 } else { 0.25 } * beat;
            j += 1;
        }
        Ok(())
    }

    /// The smallest note there is: a sweet, taken or left.
    pub(super) fn tiny(&mut self, t: f64, gain: f64) {
        let note = Play {
            mallet: Some(Mallet::Rubber),
            ..tone(self.tunes.tiny(2), 0.4, 0.6)
        };
        self.bar("one", t, note, 0.7 * gain);
    }
}
