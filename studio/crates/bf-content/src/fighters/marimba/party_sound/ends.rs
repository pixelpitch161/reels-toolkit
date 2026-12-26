//! The end of the fight, and its beginning. The Marimba has won, and the tune has its last note at last: it is the Marimba.

use bf_core::harmony::HarmonyError;
use bf_sound::synth;
use bf_sound::voice::engine2::play::{Mallet, Play};

use super::super::when::When;
use super::{Plan, dead, foley, hard, roll, tone};

impl Plan<'_> {
    /// THE DAD'S TURN.
    pub(super) fn won(&mut self, w: &When) -> Result<(), HarmonyError> {
        let beat = self.beat;
        // it strikes a pose: a chord, rolled, that wants to go on
        let posed = w.posed();
        if !w.quick {
            let low = self.tunes.tone(posed, 2, 43)?;
            let chord = [low, self.tunes.over(posed, low + 3)?, self.tunes.over(posed, low + 9)?];
            let secs = (w.lowers() - posed + 0.9 * beat).clamp(0.4, 1.6);
            for m in chord {
                self.bar("pose", posed, roll(m, secs, 0.7, 1.0, 0.4), 0.8);
            }
        }
        for j in 0..2u64 {
            self.fx("films", posed + 0.12 * j as f64, foley::click(21 + j), 0.6);
        }
        // the Dad lowers his camera: it stops filming
        self.fx("lowers", w.lowers(), foley::click(31), 0.9);
        self.fx("lowers", w.lowers() + 0.09, foley::click(32), 0.6);
        // Grandma has something for him
        self.fx("offers", w.offers(), foley::shuffle(0.16, 33), 0.36);
        self.fx("offers", w.offers() + 0.3 * beat, foley::stamp(true, 34), 0.8);
        // a child has the camera now, and the others take one step back
        for j in 0..6u64 {
            let side = [-0.7, 0.7, -0.4, 0.45, -0.15, 0.2][j as usize];
            let at = w.swaps() + (0.05 + 0.06 * j as f64) * beat;
            self.fx_at("step", at, foley::foot(j as f64 / 6.0, 40 + j), 0.8, side);
        }
        // the line that goes home, on tiptoe; and one beat of nothing
        let line = self.tunes.line(3, w.bonk)?;
        let ahead = if w.quick { 0.0 } else { beat };
        for (i, (t, m)) in line.run.iter().enumerate() {
            let at = t - ahead;
            if at < w.t_hs + 0.2 || (w.quick && i < 6) {
                continue;
            }
            self.bar("tiptoe", at, dead(*m, 0.6), 1.0);
            self.bar("tiptoe", at, dead(m - 12, 0.5), 0.75);
        }
        // BONK
        let low = self.tunes.root(w.bonk, 43)?;
        let chord = [low, self.tunes.tone(w.bonk, 2, low)?, line.last, line.last - 12];
        self.bars("bonk", w.bonk, &chord, |m| hard(m, 1.5 * beat), 1.2);
        self.air(w.bonk, 0.2, 1900.0, 0.35);
        self.fx("bonk", w.bonk, foley::whack(1.25, 51), 1.5);
        self.fx("bonk", w.bonk, foley::bonk(52), 0.8);
        self.fx("cone", w.bonk + 0.07, foley::cone(f64::from(line.last), 53), 1.2);
        for j in 0..2 {
            let t = w.bonk + (0.4 + 0.2 * j as f64) * beat;
            self.sweet(t, 3 + j, 0.9);
        }
        self.fx("photo", w.photo(), foley::shutter(54), 1.1);
        Ok(())
    }

    /// It was the piñata.
    pub(super) fn lost(&mut self, w: &When) -> Result<(), HarmonyError> {
        let (t, beat) = (w.t_hs, self.beat);
        self.fx("bursts", t, foley::burst(1.5, 61), 1.3);
        self.gliss("bursts", t, 84, 48, (w.lands() - t).max(0.2), 0.75)?;
        for j in 0..7 {
            self.sweet(t + 0.1 + 0.12 * j as f64, j * 3, 0.9);
        }
        // the children are on it
        for j in 0..22u64 {
            let u = j as f64 / 22.0;
            let side = [-0.8, 0.75, -0.3, 0.35, 0.0, -0.6, 0.6][(j % 7) as usize];
            let at = w.dives() + u * (w.takes_one() - w.dives()) * 0.9;
            self.fx_at("feet", at, foley::foot(u, 70 + j), 0.9 * (1.0 - 0.6 * u), side);
        }
        for j in 0..4u64 {
            let at = w.dives() + 0.2 + 0.2 * j as f64;
            self.fx("feet", at, foley::wrapper(0.14, 100 + j), 0.5);
        }
        // somebody takes one, and it is the last note
        self.fx("one", w.takes_one(), foley::wrapper(0.24, 110), 0.7);
        let last = Play {
            mallet: Some(Mallet::Rubber),
            ..tone(self.tunes.root(w.takes_one(), 72)?, beat, 0.6)
        };
        self.bar("one", w.takes_one(), last, 0.6);
        // and something red sails down over the winner's eyes
        let from = w.takes_one() + 0.1;
        self.fx("bandana", from, foley::cloth((w.blinds() - from).max(0.1), 111), 0.35);
        self.fx("bandana", w.blinds(), foley::wrap(112), 0.8);
        Ok(())
    }

    /// The VS card at `t`: a little hop, and it whacks its own panel.
    pub(super) fn card(&mut self, t: f64) -> Result<(), HarmonyError> {
        let (da, _) = self.tunes.da_dum(t, false)?;
        self.bar("card", t - self.beat / 3.0, tone(da, 0.15, 0.7), 0.5);
        self.fx("card", t - self.beat / 3.0, foley::stamp(false, 81), 0.8);
        self.fx("card", t - 0.17, synth::whoosh(0.18, 260.0, 1900.0, true, 82), 0.26);
        self.fx("card", t, foley::whack(1.0, 83), 1.0);
        self.fx("card", t + 0.06, foley::cone(f64::from(da), 84), 0.8);
        Ok(())
    }
}
