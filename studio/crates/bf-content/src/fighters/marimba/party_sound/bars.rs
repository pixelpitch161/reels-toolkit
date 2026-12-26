//! NO PEEKING: a line of the tune a bar, and the enemy is its last note.

use bf_core::event::Event;
use bf_core::harmony::HarmonyError;
use bf_sound::voice::engine2::play::{Mallet, Play};

use super::tunes::RUN;
use super::{BREATH, HELD, HELD_LONG, Plan, dead, first, foley, hard, int, num, over_by, roll, seed_at, shaft, tone};

/// What a whack hit, as `mb_whack` says it.
mod what {
    pub const FLOOR: i64 = 0;
    pub const BURST: i64 = 2;
    pub const POST: i64 = 3;
    pub const DAD: i64 = 4;
    pub const ROPE: i64 = 5;
    pub const FROM_ABOVE: i64 = 6;
    pub const BACKSWING: i64 = 7;
    pub const BACKHAND: i64 = 8;
    pub const ONE_OF_FOUR: i64 = 9;
    pub const OPEN_EYES: i64 = 10;
    pub const OFF_THE_ROPE: i64 = 11;
}

/// The kinds of a bar, as `mb_bar` says them.
const TUGS: i64 = 1;
const FOUR: i64 = 2;
const OPEN: i64 = 3;

/// How loud the noise of a WHACK is, over everything else in its bar.
const WHACK: f64 = 1.75;

/// How loud its note is: 1 is a note of the tune.
const LAST: f64 = 1.35;

/// The middle of the instrument, where a note is put that belongs to no line.
const MIDDLE: i32 = 67;

impl Plan<'_> {
    pub(super) fn no_peeking(&mut self, e: &Event, later: &[&Event]) -> Result<(), HarmonyError> {
        let (t, beat) = (self.on(e.t), self.beat);
        let seed = seed_at(e.t);
        match e.kind.as_str() {
            "mb_bar" => {
                self.wound = false;
                self.line(e, later)?;
            }
            // broken off: a hand on all the bars
            "mb_off" => {
                for what in [
                    "run", "thirds", "bass", "chords", "wind", "wide", "pat", "slide", "sticks",
                ] {
                    self.damp(what, e.t);
                }
            }
            // caught by the spin
            "mb_clip" => {
                self.fx("clip", t, foley::whack(0.75, seed), 0.6);
                let m = self.tunes.near(t, MIDDLE)?;
                self.bars("clip", t, &[m, m - 12], |m| tone(m, 0.3 * beat, 0.8), 0.66);
            }
            // it was hit, and spins on: the three notes of its spin twice, at double speed
            "mb_wide" => {
                let line = self.tunes.line(0, t + RUN as f64 * beat)?;
                for i in 0..6 {
                    let (_, m) = line.run[i % 3];
                    self.bar("wide", t + i as f64 * beat / 6.0, tone(m, 0.1, 0.9), 0.8);
                }
                self.air(t + 0.5 * beat, 0.45 * beat, 1500.0, 0.3);
                self.air(t + beat, 0.45 * beat, 2100.0, 0.36);
            }
            "mb_poke" => match int(e, 6) {
                0 => self.air(t + 0.05, 0.09, 2600.0, 0.2),
                1 => self.fx("poke", t, foley::pat(seed), 0.75),
                2 => self.fx("poke", t, foley::stamp(false, seed), 0.8),
                _ => self.fx("poke", t, foley::shuffle(0.09, seed), 0.4),
            },
            // a low roll grows under the wind-up, and stops short of the end
            "mb_wind" if !self.wound => {
                self.wound = true;
                let lands = num(e, 5);
                let z = if lands > t && lands < t + 2.0 * beat {
                    lands
                } else {
                    t + beat
                };
                let secs = z.min(over_by(later)) - t - 0.14 * beat;
                if secs > 0.12 {
                    let low = self.tunes.root(z, 40)?;
                    for m in [low, low + 12] {
                        self.bar("wind", t, roll(m, secs, 0.6, 0.3, 1.0), 0.32);
                    }
                }
            }
            // much too near: it pats what it has found, four times
            "mb_pat" => {
                let j = int(e, 3).rem_euclid(4) as usize;
                let m = self.tunes.near(t, MIDDLE)?;
                let m = [m, m, m, self.tunes.over(t, m)?][j];
                self.bars("pat", e.t, &[m, m - 12], |m| dead(m, 0.7), 0.6);
                self.fx("pat", e.t, foley::pat(seed), 0.8);
            }
            "mb_whack" => self.whack(e)?,
            // a gourd whose skin buzzes: every cone a tone of the chord higher
            "mb_cone" => {
                let n = int(e, 3).clamp(1, 5);
                let mut m = self.tunes.root(t, 55)?;
                for _ in 1..n {
                    m = self.tunes.over(t, m)?;
                }
                let gain = 0.95 + 0.07 * n as f64;
                self.fx("cone", t + 0.055, foley::cone(f64::from(m), seed), gain);
            }
            "mb_burst" => {
                let size = num(e, 6);
                if size > 0.0 {
                    // (a head of 0.45, 0.50, 0.55; or its number)
                    self.head = if size < 1.0 {
                        size / 0.45
                    } else {
                        1.0 + 0.11 * size.min(2.0)
                    };
                }
                self.fx("burst", t, foley::burst(1.0, seed), 2.1);
                let low = self.tunes.root(t, 43)?;
                let chord = [
                    low,
                    self.tunes.tone(t, 2, low)?,
                    self.tunes.tone(t, 1, low + 12)?,
                    low + 24,
                ];
                self.bars("burst", t, &chord, |m| hard(m, beat), 1.0);
                self.gliss("burst", t + 0.12 * beat, 84, 52, 0.8 * beat, 0.5)?;
            }
            "mb_sweet" => {
                let lies = num(e, 9);
                // (a sweet that says nothing of when it lies there falls for half a beat)
                let at = if lies >= e.t && lies < e.t + 4.0 {
                    lies
                } else {
                    e.t + 0.5 * beat
                };
                self.sweet(at, int(e, 8), 1.0);
            }
            // a child is quick
            "mb_eaten" if int(e, 4) == 2 => self.fx("eaten", e.t, foley::wrapper(0.09, seed), 0.2),
            // somebody goes on a sweet: down the bars, or up
            "mb_slide" => {
                // (its own way ends where it finds somebody, mallet first)
                let ends = match first(later, &["mb_whack", "mb_bar", "mb_off"]) {
                    Some(n) if int(e, 3) == 0 => n.t.min(num(e, 8)),
                    _ => num(e, 8),
                };
                let secs = (ends - e.t).clamp(0.2, 1.5);
                let (a, b) = if int(e, 3) == 0 { (55, 81) } else { (81, 55) };
                self.gliss("slide", t, a, b, secs, 0.6)?;
                self.fx("slide", t, foley::squeak(secs.min(0.6), 520.0, 900.0, seed), 0.16);
            }
            // the wrong customer: BOING, on the note the line was waiting for
            "mb_boing" => {
                let m = self.end_at(t)?;
                let mut low = m;
                while low > 52 {
                    low -= 12;
                }
                let secs = 2.0 * beat;
                self.fx(
                    "boing",
                    t,
                    foley::boing(bf_sound::synth::mtof(f64::from(low)), secs, seed),
                    1.2,
                );
                // two bars beside each other, slower and slower
                let (mut at, mut every) = (0.0, 0.07);
                for j in 0..14 {
                    if at > 1.6 * beat {
                        break;
                    }
                    let u = at / (1.6 * beat);
                    let bar = tone(low + 12 + j % 2, 0.09, 0.8 - 0.3 * u);
                    self.bar("boing", t + at, bar, 0.62 * (1.0 - 0.6 * u));
                    at += every;
                    every *= 1.17;
                }
                // and along both ropes
                for side in [-1.0, 1.0] {
                    let f = bf_sound::synth::mtof(f64::from(low)) * if side > 0.0 { 1.5 } else { 1.0 };
                    self.fx_at("twang", t + 0.09, foley::twang(f, seed + 5), 0.9, 0.75 * side);
                }
                if int(e, 6) == 1 {
                    self.fx("twang", t + 0.3 * beat, foley::pat(seed + 7), 1.0);
                }
            }
            "mb_slam" => self.fx("ropes", e.t, foley::twang(73.0, seed), 0.6),
            // where are they, its sweets?
            "mb_feel" => {
                for j in 0..3u64 {
                    let at = t + j as f64 * 0.17 * beat;
                    self.fx("feels", at, foley::shuffle(0.08, seed + j), 0.26 - 0.05 * j as f64);
                }
            }
            "mb_tug" => {
                let out = int(e, 3) == 1;
                let secs = if out { 0.3 } else { 0.38 } * beat;
                self.fx("tug", t, foley::tug(secs, seed), 0.85);
                let m = self.tunes.near(t, 50)? + i32::from(out);
                self.bars("tug", t, &[m, m + 12], |m| dead(m, 0.8), 0.6);
                if out {
                    self.fx("pop", t + secs, foley::pop(seed), 0.8);
                }
            }
            "mb_dad" => {
                self.fx("dad", t, foley::clack(seed), 0.95);
                let rises = num(e, 7);
                if rises > e.t && rises < e.t + 6.0 {
                    // (and films on)
                    let at = self.on(rises);
                    self.fx("films", at, foley::click(seed + 1), 0.55);
                    self.fx("films", at + 0.25 * beat, foley::click(seed + 2), 0.45);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// The last note that is due at `t`, or one from the middle of the chord.
    fn end_at(&self, t: f64) -> Result<i32, HarmonyError> {
        match self.ends.iter().rev().find(|(at, _)| (at - t).abs() < 0.05) {
            Some((_, m)) => Ok(*m),
            None => self.tunes.near(t, MIDDLE),
        }
    }

    /// One bar: the notes that run into each of its whacks, wherever those come.
    fn line(&mut self, e: &Event, later: &[&Event]) -> Result<(), HarmonyError> {
        let beat = self.beat;
        let kind = int(e, 4);
        let t0 = match num(e, 5) {
            t if (t - e.t).abs() < 0.2 => self.on(t),
            _ => self.on(e.t),
        };
        let due = match num(e, 6) {
            t if t > t0 && t < t0 + 6.0 * beat => self.on(t),
            _ => t0 + RUN as f64 * beat,
        };
        // (what comes after a broken bar, or in the next one, is not this one's)
        let cut = over_by(later);
        let within: Vec<&&Event> = later.iter().take_while(|n| n.t < cut).collect();
        let mut hits: Vec<(f64, i64)> = within
            .iter()
            .filter(|n| n.kind == "mb_whack")
            .map(|n| (self.on(n.t), int(n, 5)))
            .collect();
        if hits.is_empty() {
            hits.push((due, -1));
        }
        let of = |kind: &str| within.iter().find(|n| n.kind == kind).map(|n| self.on(n.t));
        // while it pats, and while it spins on, the line waits
        let waits: Vec<(f64, f64)> = [
            of("mb_pat").map(|t| (t, hits.iter().map(|h| h.0).find(|h| *h > t).unwrap_or(t + beat))),
            of("mb_wide").map(|t| (t, t + beat)),
            // (and while it slides across the ring on a sweet itself)
            within
                .iter()
                .find(|n| n.kind == "mb_slide" && int(n, 3) == 0)
                .map(|n| (n.t, cut)),
        ]
        .into_iter()
        .flatten()
        .collect();
        // everybody waits for it, whether it finds anybody or not
        let slides = within
            .iter()
            .find(|n| n.kind == "mb_slide" && int(n, 3) == 0)
            .map(|n| n.t);
        for (i, &(w, hit)) in hits.iter().enumerate() {
            if hit < 0 || w <= t0 + 0.2 * beat {
                continue;
            }
            let (held, secs) = match kind {
                _ if hit == what::BURST => (HELD_LONG, BREATH),
                OPEN => (HELD, 0.75 * BREATH),
                // (one breath for all four)
                FOUR if i > 0 => (HELD, w - hits[i - 1].0),
                _ => (HELD, BREATH),
            };
            // (nobody knows that it will slide)
            let room = slides.filter(|t| *t < w).map_or(secs, |t| w - t);
            self.breath(w, held, secs.min(room).max(0.05));
        }
        if kind == FOUR {
            // four sticks out of the bag
            for j in 0..4 {
                let at = t0 + 0.125 * f64::from(j) * beat;
                let m = self.tunes.tone(at, 0, 72)? + 12 * (j % 2);
                self.bar("sticks", at, shaft(m, 0.8), 0.5);
            }
        }
        let n = self.lines;
        self.lines += 1;
        let mut climbs: Option<i32> = None;
        let mut from = if kind == TUGS { t0 + beat } else { t0 };
        let mut before = -1;
        for (i, &(w, hit)) in hits.iter().enumerate() {
            let (mut notes, last) = if kind == FOUR {
                // one, three, five, eight: whatever chord comes meanwhile, always the next tone up
                let next = match climbs {
                    None => self.tunes.root(w, 60)?,
                    Some(m) => self.tunes.over(w, m)?,
                };
                climbs = Some(next);
                (Vec::new(), next)
            } else if kind == OPEN {
                let turn = self.tunes.cucaracha(n + i, w)?;
                let next = hits.get(i + 1).map_or(cut, |h| h.0);
                let mut run = turn.before;
                run.extend(turn.after.into_iter().filter(|(t, _)| *t < next - 0.2 * beat));
                (run, turn.long)
            } else {
                // the line belongs to the beat its last note was meant for, however early the whack comes
                let meant = t0 + ((w - t0) / beat - 0.15).ceil().max(1.0) * beat;
                let line = self.tunes.line(n, meant)?;
                let last = if (meant - w).abs() < 0.01 {
                    line.last
                } else {
                    self.tunes.near(w, line.last)?
                };
                let run = if before == what::ROPE { Vec::new() } else { line.run };
                (run.into_iter().filter(|(t, _)| *t < w - 0.12 * beat).collect(), last)
            };
            notes.retain(|(t, _)| {
                *t >= from - 1e-6 && *t < cut - 1e-6 && !waits.iter().any(|(a, z)| *t >= a - 1e-6 && *t < z - 1e-6)
            });
            for (t, m) in notes {
                self.run_note(t, m, 1.0 - ((w - t) / (3.0 * beat)).clamp(0.0, 1.0), t0)?;
            }
            self.ends.push((w, last));
            from = w + 0.2 * beat;
            before = hit;
        }
        Ok(())
    }

    /// One note that runs, `u` (0 to 1) of the way to the whack, with as many hands as there are by now.
    fn run_note(&mut self, t: f64, m: i32, u: f64, t0: f64) -> Result<(), HarmonyError> {
        let beat = self.beat;
        let on = ((t - t0) / beat).fract();
        let first = !(0.02..=0.98).contains(&on);
        let vel = 0.6 + 0.2 * u + if first { 0.1 } else { 0.0 };
        let note = |m: i32| Play {
            mallet: Some(Mallet::MediumYarn),
            ..tone(m, 0.3 * beat, vel)
        };
        let gain = 0.62 + 0.16 * u;
        self.bar("run", t, note(m), gain);
        if self.hands > 1 {
            let third = self.tunes.step(t, m, -2)?;
            self.bar("thirds", t, note(third), 0.6 * gain);
        }
        if self.hands > 2 {
            if first {
                let low = self.tunes.root(t, 40)?;
                for (m, g) in [(low, 0.6), (low + 12, 0.4)] {
                    self.bar("bass", t, tone(m, 0.8 * beat, 0.8), g);
                }
            } else if (on - 2.0 / 3.0).abs() < 0.05 {
                let low = self.tunes.near(t, 55)?;
                let chord = [low, self.tunes.over(t, low)?];
                self.bars("chords", t, &chord, |m| tone(m, 0.2 * beat, 0.6), 0.32);
            }
        }
        Ok(())
    }

    /// The last note, or what there is in its place.
    fn whack(&mut self, e: &Event) -> Result<(), HarmonyError> {
        let (t, beat) = (self.on(e.t), self.beat);
        let seed = seed_at(e.t);
        let last = self.end_at(t)?;
        let head = self.head;
        let under = self.tunes.under(t, last - 3)?;
        match int(e, 5) {
            // nobody there: tok, and the tune has no end
            what::FLOOR => {
                let low = self.tunes.near(t, 43)?;
                self.bars("tok", t, &[low, low + 12], |m| dead(m, 0.9), 0.8);
                self.air(t, 0.17, 1500.0, 0.26);
                self.fx("tok", t, foley::tok(seed), 1.25);
            }
            // (its note is the BOING)
            what::POST => self.thwock(t, 0.8 * head, 0.7 * WHACK),
            what::DAD => {
                self.air(t, 0.17, 1500.0, 0.26);
                self.fx("tok", t, foley::tok(seed), 1.25);
            }
            // the head goes into the ropes, and the tune hangs there with it
            what::ROPE => {
                let back = 0.5 * beat;
                self.air(t, 0.17, 1500.0, 0.26);
                self.fx("ropes", t, foley::creak(back, 0.9, seed), 0.6);
                self.fx("ropes", t, foley::twang(65.0, seed + 1), 0.9);
            }
            what::FROM_ABOVE => {
                let low = last - 24;
                self.bars("whack", t, &[last, last - 12, low.max(40)], |m| hard(m, beat), LAST);
                self.thwock(t, 1.3 * head, WHACK);
            }
            what::BACKSWING => {
                self.bars("whack", t, &[last, under], |m| hard(m, 0.5 * beat), 0.95 * LAST);
                self.thwock(t, 0.9 * head, 0.8 * WHACK);
            }
            what::BACKHAND => {
                let over = self.tunes.over(t, last)?;
                let high = if over > 81 { last } else { over };
                self.bars("whack", t, &[high, last - 12], |m| hard(m, beat), LAST);
                self.thwock(t, 0.95 * head, 0.9 * WHACK);
            }
            // (more note than noise: they are a chord, one after the other)
            what::ONE_OF_FOUR => {
                // (a hand on the one before it, so that each is heard)
                self.damp("whack", t - 0.05);
                let mut notes = vec![last, last - 12];
                if last + 12 <= 81 {
                    notes.push(last + 12);
                }
                self.bars("whack", t, &notes, |m| hard(m, beat), 1.2 * LAST);
                self.thwock(t, 0.8, 0.5 * WHACK);
            }
            hit => {
                let mut chord = vec![last, under, last - 12];
                if hit == what::OPEN_EYES {
                    chord.push(self.tunes.root(t, 43)?);
                }
                chord.dedup();
                self.bars("whack", t, &chord, |m| hard(m, beat), LAST);
                self.thwock(t, head, WHACK);
                if hit == what::OFF_THE_ROPE {
                    self.fx("twang", t, foley::twang(98.0, seed + 2), 0.6);
                }
            }
        }
        Ok(())
    }

    /// The line before Grandma comes: it runs up to `end`, where nobody is any more. Two beats of it.
    pub(super) fn line_into_nothing(&mut self, end: f64, later: &[&Event]) -> Result<(), HarmonyError> {
        let gone = first(later, &["mbb_empty"]).map_or(end, |n| n.t.min(end));
        let line = self.tunes.line(self.lines, end)?;
        self.lines += 1;
        let from = end - 2.0 * self.beat;
        for (t, m) in line.run {
            if t >= from - 1e-6 && t < gone - 1e-6 {
                self.run_note(t, m, 1.0 - (end - t) / (3.0 * self.beat), from)?;
            }
        }
        Ok(())
    }
}
