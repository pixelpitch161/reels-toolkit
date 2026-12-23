//! The three specials: KNIGHTY KNIGHT, GUARD OF HONOR and IF THE CROWN FITS.

use super::*;

/// When things happen that have no event of their own, in beats from a special's start (as in `bf_sim::brain::trumpet`'s
/// `guard` and `crown`; keep them as they are there).
mod at {
    pub(super) const STAMPS: [f64; 3] = [2.0, 2.5, 3.0];
    pub(super) const HAUL: f64 = 4.0;
    pub(super) const TAAA: f64 = 7.0;
    pub(super) const ROLLS: f64 = 1.0;
    pub(super) const CRUSH: f64 = 4.0;
    pub(super) const SEEKS: f64 = 5.0;
    pub(super) const LOCK: f64 = 7.0;
    pub(super) const CLANG: f64 = 8.0;
}

/// How far the horn sways under a sword that is too heavy, half steps.
const SWAY: f64 = 2.0;
/// How much too low the last guard plays, half steps.
const FLAT: f64 = 0.4;

/// The frequency of a MIDI note.
fn hz(m: i32) -> f64 {
    synth::mtof(f64::from(m))
}

impl Plan<'_> {
    /// KNIGHTY KNIGHT: ting, ting, and a sword that is too heavy.
    pub(super) fn knight(&mut self, e: &Event, later: &[&Event]) -> Result<(), MusicError> {
        let (t, beat, seed) = (e.t, self.beat, seed_at(e.t));
        let tq = self.on(t);
        match e.kind.as_str() {
            // a cushion is slid under the enemy, and two soft notes with it: kneel
            "tpa_start" => {
                self.thing("cushion", t + 0.1 * beat, foley::drag(0.8 * beat, 1.0, seed), 0.7);
                for (j, which) in [2, 0].into_iter().enumerate() {
                    let at = tq + 0.5 * (j as f64 + 1.0) * beat;
                    let m = self.member(at, which, 63)?;
                    self.horn("kneel", at, soft(m, 0.4 * beat, 0.6), 0.9);
                }
            }
            // the blade on one shoulder, and on the other
            "tpa_ting" => {
                let i = whole(e, 3).clamp(0, 2) as usize;
                let m = self.member(tq, [0, 2, 1][i], 91)?;
                self.thing("ting", t, foley::ting(hz(m)), 0.8);
                self.dip(tq, tq + 0.45 * beat, 0.6);
            }
            "tpa_heave" => self.reels(t, num(e, 4), later)?,
            "tpa_bonk" => {
                let m = self.near(tq, 57)?;
                let blat = Play {
                    technique: Technique::Flutter,
                    accent: 1.0,
                    ..tone(m, 0.3 * beat, 1.0)
                };
                let hit = whole(e, 5) == 1;
                self.thing("bonk", t, foley::bonk(seed), if hit { 1.9 } else { 1.0 });
                self.horn("blat", tq, blat, 1.2);
                // (it rings, and nobody says anything)
                self.dip(tq, tq + 0.85 * beat, 0.35);
            }
            "tpa_up" => {
                let m = self.near(tq, 62)?;
                self.thing("boing", t, foley::boing(hz(m)), 0.95);
            }
            _ => {}
        }
        Ok(())
    }

    /// Up goes the sword from `t` to `until`, and the herald reels under it: one long low note that sways. Then a beat of
    /// nothing at all.
    fn reels(&mut self, t: f64, until: f64, later: &[&Event]) -> Result<(), MusicError> {
        let (beat, tq) = (self.beat, self.on(t));
        let until = until.clamp(t + 0.3 * beat, t + 5.0 * beat);
        let secs = until - tq;
        // (a sway each way, and it hangs in the air at its end: up)
        let turns = (secs / (0.95 * beat)).round().max(1.0) + 0.75;
        let m = self.near(tq, 60)?.max(LOW + 2);
        let play = Play {
            vibrato: shaking(0.0, 5.0, 0.0),
            swell: swell(0.55, 1.0, secs),
            ..tone(m, secs - 0.02, 0.9)
        };
        self.held("sways", tq, play, 1.5, until)
            .warped(Warp::Sway(SWAY, turns / secs));
        let groan = foley::groan(secs, 0.5 * secs / turns, seed_at(t));
        self.bed("groan", t, groan, 0.5, until);
        self.dip(tq, until, 0.7);
        let bonk = next(later, &["tpa_bonk"]).unwrap_or(self.end);
        self.hush(until, bonk);
        Ok(())
    }

    /// GUARD OF HONOR: six guards, one voice more with each pair, and nobody breathes before the TAAA.
    pub(super) fn guard(&mut self, e: &Event, later: &[&Event]) -> Result<(), MusicError> {
        let (t, beat, seed) = (e.t, self.beat, seed_at(e.t));
        let tq = self.on(t);
        match e.kind.as_str() {
            "tpb_start" => self.falls_in(tq, later)?,
            "tpb_kick" => {
                let to = num(e, 4).max(t + 0.1);
                self.thing("slap", t, foley::slap(seed), 1.6);
                self.bed("rumble", t, foley::rumble(to - t, 8.0, (0.6, 1.0), seed + 1), 0.95, to);
            }
            "tpb_bowl" => {
                self.thing("bowl", t, foley::bowl(seed), 2.3);
            }
            "tpb_down" => {
                self.thing("flap", t, foley::flap(1.2, seed), 0.7);
            }
            // two pairs bat it on with their trumpets; the third only clicks its heels
            "tpb_pair" => {
                let i = whole(e, 3);
                if whole(e, 4) == 1 {
                    let taaa = next(later, &["tpb_taaa"]).map_or(tq + 2.0 * beat, |z| self.on(z));
                    let m = self.bite([tq; 2], taaa)?[(i.clamp(0, 1)) as usize];
                    self.thing("whap", t, foley::whap(seed), 1.5);
                    self.trumpets("stab", (tq, m, 1), 1.5, |m| Play {
                        accent: 0.9,
                        ..tone(m, 0.3 * beat, 1.0)
                    })?;
                } else {
                    self.thing("heels", t, foley::heels(seed), 1.4);
                    // nobody breathes
                    let taaa = next(later, &["tpb_taaa"]).unwrap_or(self.end);
                    self.hush(tq + 0.5 * beat, taaa);
                }
            }
            "tpb_taaa" => self.all_of_them(t, whole(e, 5) == 1)?,
            "tpb_slam" => {
                self.thing("slam", t, foley::twang(seed), 0.6);
                self.thing("slam", t, synth::thud(0.4, 160.0, 50.0, seed + 1), 0.6);
            }
            // the last guard, who was not told
            "tpb_late" => {
                let m = self.member(tq, 1, 66)?;
                let play = Play {
                    technique: Technique::SoftTongue,
                    vibrato: shaking(0.0, 5.0, 0.0),
                    ..tone(m, 0.32 * beat, 0.7)
                };
                self.horn("late", tq, play, 0.9).warped(Warp::Flat(FLAT)).alone();
                self.thing("clap", t, foley::clap(seed), 0.4).alone();
                self.hush(tq - 0.2 * beat, tq + 0.5 * beat);
            }
            _ => {}
        }
        Ok(())
    }

    /// They fall in, two at a time: boots, and a voice more in the chord with each pair. Then the carpet is pulled in.
    fn falls_in(&mut self, t: f64, later: &[&Event]) -> Result<(), MusicError> {
        let (beat, seed) = (self.beat, seed_at(t));
        self.horn("call", t + 0.25 * beat, soft(self.near(t, 67)?, 0.5 * beat, 0.6), 0.9);
        let haul = t + at::HAUL * beat;
        let still = haul - 0.5 * beat;
        for (j, b) in at::STAMPS.into_iter().enumerate() {
            let s = t + b * beat;
            self.thing("stamp", s, foley::stamp(seed + 20 * j as u64), 1.5);
            let m = self.member(s, j, [60, 64, 67][j])?;
            let holds = Play {
                accent: 0.5,
                together: j as u8 + 1,
                ..tone(m, still - s, 0.9)
            };
            self.held("holds", s, holds, 1.15, still).pan([0.0, -0.4, 0.4][j]);
        }
        self.hush(still, haul);
        self.thing("whip", haul - 0.09, foley::whip(0.09, seed + 1), 0.6)
            .alone();
        self.bed(
            "drag",
            haul,
            foley::drag(1.4 * beat, 3.0, seed + 2),
            0.8,
            haul + 1.5 * beat,
        );
        // (up to the first pair)
        let first = next(later, &["tpb_pair"]).map_or(haul + 0.5 * beat, |p| self.on(p));
        let m = self.bite([first; 2], t + at::TAAA * beat)?[0];
        let rip = Play {
            technique: Technique::HalfValve,
            scoop: slide(-900.0, 0.0, 0.4 * beat),
            ..tone(m, (first - haul - 0.02).max(0.1), 0.9)
        };
        self.held("gliss", haul, rip, 1.0, first);
        Ok(())
    }

    /// TAAA with everybody, and the tune goes on. Or everybody's "pfff".
    fn all_of_them(&mut self, t: f64, hit: bool) -> Result<(), MusicError> {
        let (tq, beat, seed) = (self.on(t), self.beat, seed_at(t));
        let m = self.bite([tq; 2], tq)?[2];
        if !hit {
            self.cracks("pfff", tq, m, 0.4 * beat, 0.8);
            self.thing("pfff", t, foley::pfff(0.8 * beat, seed), 0.6);
            return Ok(());
        }
        self.trumpets("taaa", (tq, m, 3), 2.0, |m| Play {
            accent: 1.0,
            vibrato: shaking(24.0, 5.6, 0.2),
            ..tone(m, 1.15 * beat, 1.0)
        })?;
        self.thing("punch", t, synth::thud(0.5, 160.0, 45.0, seed), 0.8);
        self.thing("punch", t, foley::slap(seed + 1), 0.7);
        self.thing("cymbal", t, synth::crash(1.2), 0.1);
        self.dip(tq, tq + 0.75 * beat, 0.5);
        self.bites += 1;
        Ok(())
    }

    /// IF THE CROWN FITS: the great roll, the crown, and the last three notes.
    pub(super) fn crown(&mut self, e: &Event, later: &[&Event]) -> Result<(), MusicError> {
        let (t, beat, seed) = (e.t, self.beat, seed_at(e.t));
        let tq = self.on(t);
        match e.kind.as_str() {
            "tpc_start" => self.great_roll(tq, later)?,
            "tpc_crush" => {
                self.thing("crush", t, foley::crush(seed), 1.8);
                let flat = Play {
                    accent: 1.0,
                    bend: slide(-300.0, 0.05, 0.2 * beat),
                    ..tone(self.near(tq, 60)?, 0.35 * beat, 1.0)
                };
                self.horn("squashed", tq, flat, 1.2);
            }
            // out it flies, like a pip: up, and down again
            "tpc_flung" => {
                let secs = (num(e, 8) - num(e, 7)).clamp(0.2, 2.0 * beat);
                let m = self.near(tq, 74)?;
                let flies = Play {
                    technique: Technique::HalfValve,
                    scoop: slide(-1200.0, 0.0, 0.5 * secs),
                    bend: slide(-700.0, 0.6 * secs, 0.4 * secs),
                    ..tone(m, secs, 0.9)
                };
                self.horn("flies", tq + 0.05, flies, 1.2);
                self.thing("whoosh", t, foley::swish(secs, seed), 0.3);
            }
            "tpc_clang" => self.clang(t, whole(e, 5) == 1, later)?,
            // it has caught up with it, and falls over it, and goes on rattling for a while
            "tpc_in" => {
                self.thing("falls", t, foley::settles(1.5, seed), 1.3);
                self.thing("falls", t, foley::clank(1.6, seed + 1), 1.1);
                self.shines(tq, later)?;
            }
            "tpc_knock" => self.knock(e, later)?,
            _ => {}
        }
        Ok(())
    }

    /// It leaps, and the whole floor begins to roll; and later a shadow looks for somebody.
    fn great_roll(&mut self, t: f64, later: &[&Event]) -> Result<(), MusicError> {
        let (beat, seed) = (self.beat, seed_at(t));
        let leaps = Play {
            scoop: slide(-700.0, 0.0, 0.3 * beat),
            ..tone(self.near(t, 67)?, 0.6 * beat, 0.9)
        };
        self.horn("leaps", t, leaps, 1.2);
        self.thing("whoosh", t, foley::swish(0.8 * beat, seed), 0.3);
        let from = t + at::ROLLS * beat;
        let crush = next(later, &["tpc_crush"]).unwrap_or(t + at::CRUSH * beat);
        let secs = crush - from;
        if secs > 0.1 {
            self.bed("great roll", from, foley::great_roll(secs, seed), 1.1, crush);
            let looms = Play {
                technique: Technique::Flutter,
                swell: swell(0.15, 1.0, secs),
                ..tone(self.near(from, 58)?, secs - 0.02, 1.0)
            };
            self.held("looms", from, looms, 1.3, crush);
            self.dip(from, crush, 0.5);
        }
        // the light goes: a low note through a mute, and a heart
        let (seeks, lock) = (t + at::SEEKS * beat, t + at::LOCK * beat);
        let clang = next(later, &["tpc_clang"]).unwrap_or(t + at::CLANG * beat);
        let dark = Play {
            mute: Mute::Cup,
            swell: swell(0.4, 1.0, lock - seeks),
            ..tone(self.near(seeks, 57)?, lock - seeks - 0.02, 0.8)
        };
        self.held("dark", seeks, dark, 0.95, lock);
        for j in 0..4 {
            let at = seeks + 0.5 * f64::from(j) * beat;
            let loud = 0.45 + 0.1 * f64::from(j);
            self.thing("heart", at, synth::thud(0.2, 110.0, 52.0, seed + 5 + j as u64), loud);
        }
        self.dip(seeks, lock, 0.35);
        // there. And down it comes
        self.thing("tick", lock, foley::tick(), 0.6).alone();
        self.bed(
            "comes",
            lock + 0.15 * beat,
            foley::swish(1.1 * beat, seed + 9),
            0.4,
            clang,
        )
        .alone();
        self.hush(lock, clang);
        Ok(())
    }

    /// CLANG. If somebody is under it, it is the herald's great moment; if not, it gets up on its edge and goes after them.
    fn clang(&mut self, t: f64, caged: bool, later: &[&Event]) -> Result<(), MusicError> {
        let (tq, seed) = (self.on(t), seed_at(t));
        let f = hz(self.member(tq, 0, 50)?);
        self.thing("clang", t, foley::bell(f, 3.4, seed), 1.5);
        self.thing("cymbal", t, synth::crash(1.8), 0.1);
        if caged {
            return self.shines(tq, later);
        }
        let end = next(later, &["tpc_in"]).unwrap_or(self.end);
        let secs = (end - t).min(9.0 * self.beat);
        if secs > 0.2 {
            self.bed("wheel", t + 0.1, foley::wheel(secs - 0.1, 9.0, seed + 3), 0.9, end);
        }
        Ok(())
    }

    /// One long shining chord, until the first knock.
    fn shines(&mut self, t: f64, later: &[&Event]) -> Result<(), MusicError> {
        let to = next(later, &["tpc_knock"])
            .unwrap_or(self.end)
            .min(self.end)
            .min(t + 6.0 * self.beat);
        let secs = to - t - 0.05;
        if secs < 0.15 {
            return Ok(());
        }
        let top = self.near(t, 76)?;
        self.trumpets("shines", (t, top, 4), 1.65, |m| Play {
            accent: 0.7,
            vibrato: shaking(20.0, 5.2, 0.35),
            swell: swell(0.75, 1.0, secs),
            ..tone(m, secs, 1.0)
        })?;
        let glints: Vec<f64> = self
            .harmony
            .chord_tones(96, 110, self.chord(t))
            .map_err(bad)?
            .into_iter()
            .map(hz)
            .collect();
        self.bed(
            "glints",
            t + 0.15,
            foley::sparkle(secs - 0.15, 14, &glints, seed_at(t)),
            0.12,
            to,
        );
        self.dip(t, to, 0.3);
        Ok(())
    }

    /// Mi, re, and a rest in which nobody breathes, and DO: a hammer on the crown, and the horn with it.
    fn knock(&mut self, e: &Event, later: &[&Event]) -> Result<(), MusicError> {
        let (t, i, beat) = (e.t, whole(e, 3).clamp(0, 2) as usize, self.beat);
        let (tq, seed) = (self.on(t), seed_at(t));
        let last = later.iter().rfind(|n| n.kind == "tpc_knock" && whole(n, 3) == 2);
        let of = last.map_or(tq + [3.0, 2.0, 0.0][i] * beat, |n| self.on(n.t));
        // (the band is far away: they need not fit on anything but each other)
        let on = self.chord(of);
        let notes = tune::fitted(self.harmony, &tune::LAST, [on; 2], on).map_err(bad)?;
        let m = notes[i];
        let hammer = foley::bell(hz(m), if i == 2 { 3.0 } else { 1.6 }, seed);
        self.thing("hammer", t, hammer, [0.75, 0.75, 1.1][i]);
        if i < 2 {
            let play = Play {
                accent: 0.9,
                ..tone(m, 0.75 * beat, 1.0)
            };
            self.horn("last three", tq, play, 1.8);
            let to = next(later, &["tpc_knock"]).unwrap_or(self.end);
            self.dip(tq, to, 0.25);
            if i == 1 {
                // nobody breathes
                self.hush((tq + 0.85 * beat).max(to - 1.15 * beat), to);
            }
            return Ok(());
        }
        // and the band is there again
        self.trumpets("last three", (tq, m, 3), 2.4, |m| Play {
            accent: 1.0,
            vibrato: shaking(26.0, 5.5, 0.3),
            ..tone(m, 2.5 * beat, 1.0)
        })?;
        self.thing("clang", t, foley::bell(hz(m - 12), 3.0, seed + 2), 0.7);
        self.thing("cymbal", t, synth::crash(2.2), 0.14);
        Ok(())
    }
}
