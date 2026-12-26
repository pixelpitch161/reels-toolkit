//! What only the fight that is really played has: luck, the time, and everything that is written down for the record.
//!
//! Hits lead up to the big beat or ring on after it, so things are not written down in the order of their time; the
//! record sorts them. "Now" in this crate means: in the order they are played.

use bf_core::rng::Generator;

use crate::kit::Slot;
use crate::lights::Lights;
use crate::record::{Event, How, Light, What};
use crate::state::{Field, Fight};

/// The video is four beats ahead of the fight's own time: its first bar is the line-up card.
pub(crate) const CARD: f64 = 4.0;

/// Which notes music is played on, by how many of them there are in a beat: thirty-second notes, and those of a triplet or a
/// sextuplet.
const NOTES: (f64, f64) = (8.0, 6.0);

/// The moment nearest to `beat` that music is played on, a note of [`NOTES`]. Whoever is hit is so on one of them, however long
/// something flew or rolled until it got there, and so is every step: they are played by the instruments, in time with the
/// band.
fn in_time(beat: f64) -> f64 {
    let near = |parts: f64| (beat * parts).round() / parts;
    let (straight, swung) = (near(NOTES.0), near(NOTES.1));
    // (the straight one where both are as near)
    if (swung - beat).abs() + 1e-9 < (straight - beat).abs() {
        swung
    } else {
        straight
    }
}

/// The first such moment that isn't before `beat`.
fn next_in_time(beat: f64) -> f64 {
    let next = |parts: f64| (beat * parts - 1e-6).ceil() / parts;
    next(NOTES.0).min(next(NOTES.1))
}

/// Luck, time and the log of a fight.
pub(crate) struct Tape {
    /// Its random numbers.
    luck: Generator,
    /// Which specials are ready.
    pub lights: Lights,
    /// The turn being played, missed ones counted.
    sn: u32,
    /// The fight's time in beats: turn `n` hits at `4 * n`.
    t: f64,
    /// How much later the hit being played comes (below 0: sooner).
    later: f64,
    log: Vec<Event>,
}

impl Tape {
    /// An empty one that takes its luck from `luck`.
    pub fn new(luck: Generator) -> Tape {
        Tape {
            luck,
            lights: Lights::default(),
            sn: 0,
            t: 0.0,
            later: 0.0,
            log: Vec::new(),
        }
    }

    /// The video's beat just now.
    pub fn beat(&self) -> f64 {
        (self.t + self.later) + CARD
    }

    /// When a hit that lands now is heard and seen: at the nearest moment that is [`in_time`].
    pub fn beat_heard(&self) -> f64 {
        in_time(self.beat())
    }

    /// Writes `what` down, and says at which beat.
    fn write(&mut self, what: What) -> f64 {
        /// How many beats before now it looks for something that is still to come: whatever was written before that is over.
        /// (Turns can't be counted instead: one that is missed takes no time, and several can be missed in a row.)
        const LATELY: f64 = 8.0;
        let sn = self.sn;
        let heard = what.is_heard();
        let now = if heard { self.beat_heard() } else { self.beat() };
        let lately = self.log.iter().rev().take_while(|e| e.beat > now - LATELY);
        // (a later hit may have been played before this)
        let after = lately
            .filter(|e| what.follows(&e.what))
            .map(|e| e.beat)
            .fold(now, f64::max);
        let beat = if heard && after > now {
            next_in_time(after)
        } else {
            after
        };
        self.log.push(Event { beat, sn, what });
        beat
    }

    /// The log and the lights, in time order.
    pub fn finished(mut self) -> (Vec<Event>, Vec<Light>) {
        self.log.sort_by(|a, b| a.beat.total_cmp(&b.beat));
        // (somebody may have been sent somewhere for a later beat, and be out before that)
        let outs = self.log.iter().filter_map(|e| match e.what {
            What::Out { who, .. } => Some((who, e.beat)),
            _ => None,
        });
        let outs: Vec<(usize, f64)> = outs.collect();
        self.log.retain(|e| match e.what {
            What::Move { who, .. } => !outs.iter().any(|&(it, beat)| it == who && beat < e.beat),
            _ => true,
        });
        (self.log, self.lights.list())
    }

    /// What is written down so far, in the order it was played.
    #[cfg(test)]
    pub fn written(&self) -> &[Event] {
        &self.log
    }
}

impl What {
    /// Whether this is played by an instrument, or shown with a note that is: all but the ways somebody is taken or takes by
    /// itself, and what is only told to the drawings, which has its own time.
    fn is_heard(&self) -> bool {
        !matches!(
            self,
            What::Move { how: How::Own, .. } | What::Comes { .. } | What::Does { .. } | What::Goes { .. }
        )
    }

    /// Whether this can't come before `other`, that is written down already, in the time of the fight either: nobody goes
    /// back to where it was, and nothing goes away before the last thing it did.
    fn follows(&self, other: &What) -> bool {
        match (self, other) {
            (What::Move { who, .. }, What::Move { who: it, .. }) => who == it,
            (What::Goes { id, .. }, What::Does { id: Some(it), .. } | What::Comes { id: it, .. }) => id == it,
            (What::Does { id: Some(id), .. }, What::Comes { id: it, .. }) => id == it,
            // (the hit that knocks somebody out is its last one, and it doesn't play its own move after that)
            (
                What::Hurt { who, hp: 0, .. } | What::Out { who, .. },
                What::Hurt { who: it, .. } | What::Strike { who: it, .. },
            ) => who == it,
            _ => false,
        }
    }
}

impl Fight {
    /// Sets the time to `t` beats (turn `n` hits at `4 * n`).
    pub fn set_time(&mut self, t: f64) {
        let sn = self.now.sn.into();
        if let Some(tape) = &mut self.tape {
            (tape.sn, tape.t, tape.later) = (sn, t, 0.0);
        }
    }

    /// The time in beats, if this fight is really played: in a head none goes by.
    pub fn now_is(&self) -> Option<f64> {
        self.tape.as_ref().map(|t| t.t + t.later)
    }

    /// A random number, if this fight is really played: nobody knows them before.
    pub fn luck(&mut self) -> Option<f64> {
        self.tape.as_mut().map(|t| t.luck.random())
    }

    /// Back from what comes later than its time, or sooner.
    pub fn on_time(&mut self) {
        if let Some(tape) = &mut self.tape {
            tape.later = 0.0;
        }
    }

    /// Does something `beats` later (below 0: sooner) than now.
    pub fn later(&mut self, beats: f64, what: impl FnOnce(&mut Fight)) {
        let before = self.tape.as_ref().map(|t| t.later);
        if let Some(tape) = &mut self.tape {
            tape.later += beats;
        }
        what(self);
        if let (Some(tape), Some(before)) = (&mut self.tape, before) {
            tape.later = before;
        }
    }

    /// For how many more beats the move being played still hits `v`: what goes off over that move (somebody's echo, a
    /// blade over its head) hurts it after that, not in the middle. Nothing for the move's own hits.
    pub fn still_hit(&self, v: usize) -> f64 {
        let Some(tape) = self.tape.as_ref().filter(|_| !self.now.hitting) else {
            return 0.0;
        };
        let now = tape.log.iter().rev().take_while(|e| e.sn == tape.sn);
        let hits = now.filter(|e| matches!(e.what, What::Hurt { who, .. } if who == v));
        hits.map(|e| e.beat - tape.beat()).fold(0.0, f64::max)
    }

    /// For how many more beats `v` still moves, as written down so far: a move may have played a later one of its hits before
    /// this one, and nobody goes back in time. What sends it somewhere over that waits for so long.
    pub fn still_moves(&self, v: usize) -> f64 {
        let Some(tape) = &self.tape else { return 0.0 };
        let lately = tape.log.iter().rev().take_while(|e| e.sn + 1 >= tape.sn);
        let its = lately.filter(|e| matches!(e.what, What::Move { who, .. } if who == v));
        its.map(|e| e.beat - tape.beat()).fold(0.0, f64::max)
    }

    /// When `v` took the steps of its walk in this turn, in beats from now, the first one first: for what has come along behind
    /// it and only gets onto the stage with its move. (In a head no time goes by, and there are none.)
    pub fn stepped(&self, v: usize) -> Vec<f64> {
        let Some(tape) = &self.tape else { return Vec::new() };
        let lately = tape.log.iter().rev().take_while(|e| e.sn == tape.sn);
        let its = |e: &&Event| matches!(e.what, What::Move { who, how: How::Step, .. } if who == v);
        let mut steps: Vec<f64> = lately.filter(its).map(|e| e.beat - tape.beat()).collect();
        steps.reverse();
        steps
    }

    /// For how many more beats `v` is on its way to where it was sent last, as written down so far: when it gets there, not when
    /// it sets off as [`Fight::still_moves`] has it. What stands there meets it after that, but no later than the next turn
    /// begins: that one may be its own.
    pub fn still_comes(&self, v: usize) -> f64 {
        let Some(tape) = &self.tape else { return 0.0 };
        let there = tape.log.iter().rev().find_map(|e| match e.what {
            What::Move { who, way: Some(w), .. } if who == v => Some(e.beat + if w.lands { 0.0 } else { w.beats }),
            What::Move {
                who, how: How::Step, ..
            } if who == v => Some(e.beat),
            // (it was pushed, and the picture takes half a beat for that)
            What::Move { who, .. } if who == v => Some(e.beat + 0.5),
            _ => None,
        });
        let next = self.now.hit + 1.0 + CARD;
        there.map_or(0.0, |t| (t.min(next) - tape.beat()).max(0.0))
    }

    /// For how many more beats this turn goes on, as written down so far: a move may have played all that comes later already.
    /// What comes over whoever plays it waits for so long.
    pub fn still_plays(&self) -> f64 {
        let Some(tape) = &self.tape else { return 0.0 };
        let now = tape.log.iter().rev().take_while(|e| e.sn == tape.sn);
        now.map(|e| e.beat - tape.beat()).fold(0.0, f64::max)
    }

    /// How much is written down so far, for [`Fight::note_before`].
    pub fn written_so_far(&self) -> usize {
        self.tape.as_ref().map_or(0, |t| t.log.len())
    }

    /// Writes something down before what came after the first `so_far` things.
    pub fn note_before(&mut self, so_far: usize, what: What) {
        if let Some(tape) = &mut self.tape {
            tape.write(what);
            tape.log[so_far..].rotate_right(1);
        }
    }

    /// Writes something down, if this fight is really played.
    pub fn note(&mut self, what: impl FnOnce(&Field) -> What) {
        if let Some(tape) = &mut self.tape {
            tape.write(what(&self.field));
        }
    }

    /// Writes down that `who` is out: all of its lights go dark with that.
    pub fn show_out(&mut self, who: usize, by: usize) {
        if let Some(tape) = &mut self.tape {
            let beat = tape.write(What::Out { who, by });
            tape.lights.out(beat, who);
        }
    }

    /// From now on everybody may play `slot`.
    pub fn open(&mut self, slot: Slot) {
        let living = self.living();
        if let Some(tape) = &mut self.tape {
            for who in living {
                tape.lights.open(tape.beat_heard(), who, slot);
            }
        }
    }

    /// The specials `who` may play now, the one it would rather play first: LOW, and unless its side's last turn was an
    /// LV2 or LV3 (`rests`), those.
    pub fn specials(&self, who: usize, rests: bool) -> Vec<Slot> {
        let lit = |slot: &Slot| self.tape.as_ref().is_some_and(|t| t.lights.lit(who, *slot));
        let may = |slot: &Slot| lit(slot) && (*slot == Slot::Low || !rests);
        [Slot::Low, Slot::Lv2, Slot::Lv3].into_iter().filter(may).collect()
    }

    /// The big beat: `who` plays `slot`.
    pub fn strike(&mut self, who: usize, slot: Slot) {
        self.note(|_| What::Strike { who, slot });
        if let Some(tape) = &mut self.tape
            && slot.special()
        {
            tape.lights.played(tape.beat_heard(), who, slot);
        }
    }

    /// The light of `who`'s LOW follows its health.
    pub fn show_health(&mut self, who: usize) {
        let hp = self.hp(who);
        // (all lights of one that goes out do so with the word of it)
        if let Some(tape) = self.tape.as_mut().filter(|_| hp > 0) {
            tape.lights.health(tape.beat_heard(), who, hp);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::Way;
    use crate::stage::Sq;

    #[test]
    fn what_has_to_wait_for_a_way_is_on_a_note_too() {
        let mut tape = Tape::new(Generator::new(1));
        let to = Sq::new(0, 0);
        let step = |how| What::Move {
            who: 0,
            to,
            how,
            way: None,
        };
        let sent = What::Move {
            who: 0,
            to,
            how: How::Own,
            way: Some(Way::HOP),
        };
        tape.t = 0.9;
        assert_eq!(tape.write(sent), 4.9, "it has a time of its own");
        tape.t = 0.5;
        assert_eq!(tape.write(step(How::Push)), 5.0, "but not somebody who only makes room");
        assert_eq!(tape.write(step(How::Step)), 5.0);
        tape.t = 1.26;
        assert_eq!(tape.write(step(How::Step)), 5.25, "(as it always was)");
    }
}
