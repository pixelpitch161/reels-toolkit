//! RED CARPET, its standard attack: the roll, the ride, the rug, and ta, ta, TAAA.

use super::*;

/// What a roll stops rolling at.
const FOUND: [&str; 3] = ["tp_bowl", "tp_rope", "tp_log"];
/// How long its TAAA is, in beats, and how loud, in notes of its tune.
const LONG: f64 = 1.2;
const TAAA: f64 = 1.9;

impl Plan<'_> {
    pub(super) fn carpet(&mut self, e: &Event, later: &[&Event]) -> Result<(), MusicError> {
        let (t, beat) = (e.t, self.beat);
        let seed = seed_at(t);
        match e.kind.as_str() {
            "tp_start" => {
                self.blows = [num(e, 5), num(e, 6), num(e, 7)];
                // (a carpet that is pulled wants both hands)
                if whole(e, 3) != 1 {
                    self.call(self.on(num(e, 4)))?;
                }
            }
            // THUMP. (Once a fight it is a hand towel, and says so.)
            "tp_drop" => {
                let towel = whole(e, 9) == 1;
                let heft = if towel { 0.5 } else { 1.0 };
                self.thing("thump", t, foley::thump(heft, seed), if towel { 0.8 } else { 2.3 });
            }
            "tp_kick" => {
                self.thing("slap", t, foley::slap(seed), 1.6);
                self.rolls(t, later, (0.45, 1.0), seed);
            }
            // off the ropes, and back it comes
            "tp_rope" => {
                self.thing("twang", t, foley::twang(seed), 0.9);
                self.rolls(t, later, (0.6, 1.0), seed);
            }
            "tp_bowl" => {
                self.thing("bowl", t, foley::bowl(seed), 2.4);
            }
            "tp_laid" => {
                self.thing("flap", t, foley::flap(1.0, seed), 0.7);
            }
            "tp_log" => self.log_roll(t, num(e, 5) - t, seed)?,
            "tp_grip" => self.grip(t, num(e, 6), later)?,
            "tp_yank" => self.yank(e, later)?,
            "tp_ta" => self.blow(e, later)?,
            "tp_wrap" => {
                self.thing("wrap", t, foley::flap(1.3, seed), 1.0);
                self.thing("wrap", t + 0.03, foley::drag(0.8 * beat, 3.0, seed + 1), 0.6);
                // up and round, and in it is
                let m = self.bite([t; 2], t)?[1];
                let fwip = Play {
                    technique: Technique::HalfValve,
                    scoop: slide(-700.0, 0.0, 0.3 * beat),
                    ..tone(m, 0.4 * beat, 0.8)
                };
                self.horn("fwip", self.on(t), fwip, 0.8);
            }
            // the rug is beaten: ta, ta, once more
            "tp_whap" => {
                let (i, tq) = ((whole(e, 3) - 1).clamp(0, 1) as usize, self.on(t));
                let m = self.bite([tq; 2], self.lands(later).unwrap_or(tq))?[i];
                self.thing("whap", t, foley::whap(seed), 1.8);
                self.ta("ta", tq, m, true);
            }
            "tp_open" => {
                // (it lands unless something of the enemy's kept it off)
                let hit = next(later, &["tp_honour"]).is_some_and(|h| h < t + 0.01);
                self.thing("open", t, foley::flap(1.4, seed), 1.0);
                self.taaa(t, hit)?;
            }
            "tp_slam" => {
                // (the GUARD OF HONOR has a slam of its own)
                if next(later, &["tpb_slam"]).is_none_or(|s| s > t + 0.01) {
                    self.thing("slam", t, foley::twang(seed), 0.45);
                    self.thing("slam", t, synth::thud(0.3, 160.0, 60.0, seed + 1), 0.4);
                }
            }
            "tp_honour" => self.honour(t, whole(e, 3), seed)?,
            // the feather sweeps the floor
            "tp_bow" => {
                self.thing("feather", t + 0.3 * beat, foley::swish(0.55 * beat, seed), 0.14);
            }
            // broken off: a puff, and that was that
            "tp_off" => {
                self.thing("off", t, foley::pfff(0.22, seed), 0.14);
            }
            _ => {}
        }
        Ok(())
    }

    /// While it bows it plays the last bite over to itself, far away: that is where the tune was. (Before the first there is
    /// only the pick-up.)
    fn call(&mut self, t: f64) -> Result<(), MusicError> {
        let beat = self.beat;
        self.thing("breath", t + 0.02, foley::breath(0.2 * beat, seed_at(t)), 0.06);
        let ch = self.chord(t + 0.5 * beat);
        let Some(last) = self.bites.checked_sub(1) else {
            let [sol, ..] = self.bite([t + 0.5 * beat; 2], t + 0.5 * beat)?;
            self.horn("call", t + 0.5 * beat, soft(sol, 0.42 * beat, 0.6), 0.75);
            return Ok(());
        };
        let notes = tune::fitted(self.harmony, tune::next(last), [ch; 2], ch).map_err(bad)?;
        for (j, m) in notes.into_iter().enumerate() {
            let secs = [0.2, 0.2, 0.36][j] * beat;
            self.horn("call", t + 0.25 * (j as f64 + 1.0) * beat, soft(m, secs, 0.6), 0.7);
        }
        Ok(())
    }

    /// The roll rolls from `t` until it has found somebody, or something.
    fn rolls(&mut self, t: f64, later: &[&Event], loud: (f64, f64), seed: u64) {
        let to = next(later, &FOUND)
            .unwrap_or(self.end)
            .min(self.end)
            .min(t + 4.0 * self.beat);
        if to > t + 0.04 {
            self.bed("rumble", t, foley::rumble(to - t, 6.5, loud, seed + 3), 0.75, to);
        }
    }

    /// It runs on its own roll, `secs` long: eight quick feet, and the horn as quick, with its nose in the air.
    fn log_roll(&mut self, t: f64, secs: f64, seed: u64) -> Result<(), MusicError> {
        let beat = self.beat;
        let secs = secs.clamp(0.25 * beat, 2.0 * beat);
        self.bed("rumble", t, foley::rumble(secs, 9.0, (1.0, 0.4), seed), 0.45, t + secs);
        for j in 0..8u64 {
            let at = t + secs * j as f64 / 8.0;
            let high = if j.is_multiple_of(2) { 0.0 } else { 1.0 };
            self.thing("feet", at, foley::patter(high, seed + j), 0.7);
        }
        let tq = self.on(t);
        let m = self.near(tq, 67)?;
        let other = self.under(tq, m, 1)?.first().copied().unwrap_or(m);
        for j in 0..4usize {
            let play = Play {
                mute: Mute::Cup,
                ..tone(if j.is_multiple_of(2) { m } else { other }, 0.13 * beat, 0.7)
            };
            self.horn("trips", tq + 0.25 * secs * j as f64, play, 0.6);
        }
        Ok(())
    }

    /// The old carpet's end is in its gloves until `to`: cloth creaks, and the horn strains with it.
    fn grip(&mut self, t: f64, to: f64, later: &[&Event]) -> Result<(), MusicError> {
        let end = next(later, &["tp_yank"])
            .unwrap_or(self.end)
            .min(self.end)
            .min(to.max(t + 0.1));
        let secs = (end - t).max(0.1);
        self.bed("creak", t, foley::creak(secs, seed_at(t)), 1.3, end);
        let m = self.near(self.on(t), 58)?;
        let strains = Play {
            technique: Technique::Flutter,
            mute: Mute::Cup,
            swell: swell(0.35, 1.0, secs),
            ..tone(m, secs - 0.02, 0.7)
        };
        self.held("strains", self.on(t), strains, 0.7, end);
        Ok(())
    }

    /// YANK: a crack, and whoever stands on it rides in on a slide up into the next ta. (With nobody on it, it sags.)
    fn yank(&mut self, e: &Event, later: &[&Event]) -> Result<(), MusicError> {
        let (t, seed) = (e.t, seed_at(e.t));
        let secs = (num(e, 11) - num(e, 10)).clamp(0.1, 2.0 * self.beat);
        let end = next(later, &["tp_ta"]).unwrap_or(self.end).min(self.end);
        let rides = whole(e, 12) == 1;
        let lead = 0.09;
        self.thing(
            "whip",
            t - lead,
            foley::whip(lead, seed),
            if rides { 0.95 } else { 0.6 },
        );
        self.bed("drag", t, foley::drag(secs, 1.0, seed + 4), 0.4, end);
        let tq = self.on(t);
        let land = self.lands(later).unwrap_or(self.blows[2]);
        let m = self.bite([tq + secs; 2], land)?[0];
        let gliss = Play {
            technique: Technique::HalfValve,
            accent: 0.6,
            ..tone(m, secs - 0.02, 0.9)
        };
        let gliss = if rides {
            Play {
                scoop: slide(-1000.0, 0.0, 0.88 * secs),
                swell: swell(0.7, 1.0, secs),
                ..gliss
            }
        } else {
            Play {
                bend: slide(-700.0, 0.1, 0.5 * secs),
                swell: swell(0.8, 0.2, 0.6 * secs),
                ..tone(m, 0.6 * secs, 0.7)
            }
        };
        self.held("gliss", tq, gliss, 1.05, end);
        Ok(())
    }

    /// When the TAAA of the phrase that is going on lands, or goes by.
    fn lands(&self, later: &[&Event]) -> Option<f64> {
        later
            .iter()
            .take_while(|n| !OVER.contains(&n.kind.as_str()))
            .find(|n| n.kind == "tp_open" || n.kind == "tp_ta" && whole(n, 3) == 2)
            .map(|n| self.on(n.t))
    }

    /// One of the three gloves is there, or goes by.
    fn blow(&mut self, e: &Event, later: &[&Event]) -> Result<(), MusicError> {
        let (t, i) = (e.t, whole(e, 3).clamp(0, 2) as usize);
        let (hit, tq) = (whole(e, 8) == 1, self.on(e.t));
        let last = self.lands(later).unwrap_or(self.blows[2].max(tq));
        if i < 2 {
            let m = self.bite([tq; 2], last)?[i];
            self.ta("ta", tq, m, hit);
            if hit {
                self.thing("glove", t, foley::slap(seed_at(t)), 0.8);
            }
            if i == 1 {
                self.fermata(tq, m, later);
            }
            return Ok(());
        }
        if whole(e, 9) == 1 {
            // backwards, at somebody right behind it: the two small notes are only a pick-up
            let small = [tq - 0.5 * self.beat, tq - 0.25 * self.beat];
            let notes = self.bite(small, tq)?;
            for j in 0..2 {
                self.ta("pick-up", small[j], notes[j], false);
            }
        }
        self.taaa(t, hit)
    }

    /// A small note of the tune. One that hits nobody is only half there.
    fn ta(&mut self, what: &'static str, t: f64, m: i32, hit: bool) {
        let play = Play {
            accent: if hit { 0.6 } else { 0.1 },
            ..tone(m, 0.36 * self.beat, if hit { 0.9 } else { 0.6 })
        };
        self.horn(what, t, play, if hit { 1.5 } else { 0.8 });
    }

    /// The fermata: the big glove waits for whoever it is meant for, and the note before it is held until it comes.
    fn fermata(&mut self, t: f64, m: i32, later: &[&Event]) {
        let end = next(later, &["tp_ta", "tp_wrap"]).unwrap_or(self.end).min(self.end);
        if next(later, &["tp_hold"]).is_none_or(|h| h > end) {
            return;
        }
        let (at, z) = (t + 0.36 * self.beat, self.on(end) - 0.03);
        if z > at + 0.1 {
            let holds = Play {
                slur_from: Some(f64::from(m)),
                vibrato: shaking(18.0, 5.4, 0.25),
                swell: swell(0.4, 1.0, z - at),
                ..tone(m, z - at, 0.9)
            };
            self.held("holds", at, holds, 1.25, z);
            self.dip(at, end, 0.55);
        }
    }

    /// TAAA at `t`: the third note of the bite, long, with a little of the lips in it, and the tune goes on. Or "pfff", and
    /// it does not.
    fn taaa(&mut self, t: f64, hit: bool) -> Result<(), MusicError> {
        let (tq, beat, seed) = (self.on(t), self.beat, seed_at(t));
        let m = self.bite([tq; 2], tq)?[2];
        if !hit {
            self.cracks("pfff", tq, m, 0.4 * beat, 0.7);
            self.thing("pfff", t, foley::pfff(0.6 * beat, seed), 0.5);
            return Ok(());
        }
        let play = Play {
            accent: 1.0,
            vibrato: shaking(26.0, 5.7, 0.2),
            ..tone(m, LONG * beat, 1.0)
        };
        self.horn("taaa", tq, play, TAAA);
        self.thing("punch", t, synth::thud(0.34, 165.0, 58.0, seed), 0.8);
        self.thing("punch", t, foley::slap(seed + 1), 0.9);
        self.dip(tq, tq + 0.9 * beat, 0.6);
        self.bites += 1;
        Ok(())
    }

    /// A note that cracks: a wrong one first, by a hair, and then half a valve and hardly any lip, and it sags.
    pub(super) fn cracks(&mut self, what: &'static str, t: f64, m: i32, secs: f64, gain: f64) {
        let wrong = m + 4;
        self.horn("kicks", t, tone(wrong, LEAST, 0.8), 0.6 * gain);
        let play = Play {
            technique: Technique::HalfValve,
            slur_from: Some(f64::from(wrong)),
            swell: swell(1.0, 0.5, secs),
            ..tone(m, secs, 0.7)
        };
        self.horn(what, t + LEAST, play, gain)
            .warped(Warp::Sags(1.5, 0.45 * secs, secs));
    }

    /// What the enemy has to wear from now on is put on it: a feather, a coin of metal, iron, silk. (The crown has a bell.)
    fn honour(&mut self, t: f64, which: i64, seed: u64) -> Result<(), MusicError> {
        let beat = self.beat;
        match which {
            0 => {
                self.thing("plume", t + 0.4 * beat, foley::swish(0.35, seed), 0.2);
            }
            1 => {
                let at = t + 0.5 * beat;
                let f = synth::mtof(f64::from(self.near(at, 97)?));
                self.thing("medal", at, foley::medal(f), 0.35);
            }
            2 => {
                self.thing("visor", t + 0.5 * beat, foley::clack(seed), 0.9);
            }
            3 => {
                self.thing("sash", t + 0.4 * beat, foley::swish(0.4, seed), 0.2);
            }
            _ => {}
        }
        Ok(())
    }
}
