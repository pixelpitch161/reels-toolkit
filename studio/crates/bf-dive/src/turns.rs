//! The start and the end of a turn, and the walk in it.

use crate::moves::{Aim, Along};
use crate::record::{How, What};
use crate::state::{Fight, Row};

impl Fight {
    /// The turn of `me` starts. It may go out over that.
    pub fn start_turn(&mut self, me: usize) {
        (self.now.beats, self.now.steps, self.now.halted) = (0, 0, false);
        (self.now.start, self.now.path) = (self.of(me).at, Row::new());
        self.stays_start(me);
    }

    /// `me` misses its turn: that is over at once, and it can play the next one.
    pub fn skip_turn(&mut self, me: usize) {
        self.note(|_| What::Skip { who: me });
        self.of_mut(me).freeze = false;
        self.turn_over(me);
        self.stays_end(me);
    }

    /// The turn of `me` is over (it may have gone out on its way).
    pub fn end_turn(&mut self, me: usize) {
        if self.alive(me) {
            self.turn_over(me);
        }
        self.stays_end(me);
    }

    /// What `me` has hit is forgotten, and it waits one turn less for its LV2 and LV3.
    fn turn_over(&mut self, me: usize) {
        self.remember_walk(me);
        self.of_mut(me).hit = false;
        if let Some(tape) = &mut self.tape {
            tape.lights.turn_over(tape.beat_heard(), me);
        }
    }

    /// What is being played takes the whole stage for so many more `beats`, into the next turn: whoever has that one takes its
    /// steps after it.
    pub fn holds(&mut self, beats: f64) {
        if let Some(now) = self.now_is() {
            self.now.held = self.now.held.max(now + beats);
        }
    }

    /// Whether who is walking just now walks right through everybody.
    fn passes(&self) -> bool {
        let ghost = |v: usize| self.field.kit[v].ghost || self.limits(v, 0).through;
        self.now.through || self.now.walks.map(usize::from).is_some_and(ghost)
    }

    /// `me` walks along `path`: one step a beat up to the beat before its hit, or two a beat for who walks further than
    /// three squares, and a bit closer together than that for six. With a move that begins `lead` beats before its hit
    /// it has arrived by then, in even steps, as long ones as there is time for. Somebody may make it run instead
    /// ([`crate::state::Now::runs`]). `goes_along` happens on every step.
    /// The beats go by meanwhile for what stays on the stage. Its walk is over early when it goes out on its way, or
    /// when something stops it, sends it elsewhere or gets in its way.
    pub fn walk(&mut self, me: usize, path: Row, lead: f64, goes_along: Option<(Along, Aim)>) {
        let (n, t) = (path.len(), self.now.hit);
        (self.now.start, self.now.path, self.now.steps) = (self.of(me).at, Row::new(), 0);
        if n == 0 {
            return;
        }
        // (more than five begin with the turn, too)
        let space = match n {
            0..=3 => 1.0,
            4 | 5 => 0.5,
            _ => 2.0 / (n - 1) as f64,
        };
        let (mut last, mut space) = (t - 1.0, space);
        if let Some(runs) = self.now.runs {
            (last, space) = (t - 3.0 + runs * (n - 1) as f64, runs);
        } else if lead > 0.0 {
            // (whatever comes before its hit, its steps are on the beat)
            let lead = (lead * 8.0).ceil() / 8.0;
            let fits = |space: &f64| space * n as f64 <= 3.0 - lead;
            space = [1.0, 0.5, 0.25].into_iter().find(fits).unwrap_or(0.125);
            last = t - lead - space;
        }
        // (what is closer together stays on the notes of a run in triplets, or it is on straight ones again)
        let closer = if self.now.runs.is_some() {
            [1.0 / 3.0, 1.0 / 6.0]
        } else {
            [0.5, 0.25]
        };
        let straight = |last: f64| ((last - 1e-6) * 8.0).ceil() / 8.0;
        // (who gets back onto the stage in the middle of that takes its steps after it, never two of them at once)
        let lands = self.now_is().map_or(f64::MIN, |now| now + self.still_moves(me));
        if n > 1 && lands + 0.1 > last - space * (n - 2) as f64 {
            let fits = |space: &f64| lands + space * n as f64 <= last + 1e-6;
            space = closer.into_iter().find(fits).unwrap_or(0.125);
            last = last.max(lands + space * n as f64);
            if space == 0.125 {
                last = straight(last);
            }
        }
        // (nor does anybody set out while the move before still has the whole stage, if there is time enough to wait)
        let held = if self.is_real() { self.now.held } else { 0.0 };
        if held + 0.4 > last - space * (n - 1) as f64 {
            let fits = |space: &f64| held + space * n as f64 <= last + 1e-6;
            space = [space, closer[0], closer[1]].into_iter().find(fits).unwrap_or(0.125);
            let latest = last.max(t - lead.max(0.875) - 0.125);
            last = last.max(held + space * n as f64).min(latest);
            if space == 0.125 {
                last = straight(last);
            }
        }
        (self.now.walks, self.now.halted) = (Some(me as u8), false);
        for (i, q) in path.into_iter().enumerate() {
            let from = self.at(me);
            let elsewhere = i > 0 && path.get(i - 1) != Some(from);
            if !self.alive(me) || self.now.halted || elsewhere || self.shut_to(q, me) {
                break;
            }
            // (nobody ends its walk on somebody)
            let passes = self.passes() || self.stood.over.has(q);
            if self.who(q).is_some_and(|v| v != me) && (i + 1 == n || !passes) {
                break;
            }
            let time = last - space * (n - 1 - i) as f64;
            // (the beats before this one are over; those at the same time come after the step)
            self.beats(me, (time - t + 3.0 - 1e-6).ceil().clamp(0.0, 3.0) as u8);
            // (what stays on the stage may have put it out on one of them, stopped it, or sent it elsewhere)
            if !self.alive(me) || self.now.halted || self.at(me) != from {
                break;
            }
            self.set_time(time);
            // (it never sees that, so it doesn't get past it, and its walk is over)
            if self.runs_into(me, from, q) {
                self.now.halted = true;
                break;
            }
            self.lift(me);
            self.of_mut(me).at = q as u8;
            self.of_mut(me).also.remove(q);
            // (who walks right through others is on their square for a step)
            if self.who(q).is_none() {
                self.stand(q, Some(me));
            }
            self.now.path.push(q);
            self.now.steps += 1;
            self.now.stepped = t - time;
            self.note(|f| What::Move {
                who: me,
                to: f.sq(q),
                how: How::Step,
                way: None,
            });
            self.has_moved(me, from, q, How::Step);
            if let Some((along, aim)) = goes_along.filter(|_| self.alive(me)) {
                along(self, me, aim, from, q);
            }
        }
        self.now.walks = None;
        if !self.alive(me) {
            self.lift(me);
        } else if self.who(self.at(me)) != Some(me) && !self.of(me).away {
            // (stopped on somebody's square, it makes room)
            self.put(me, self.at(me));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::fighters::testing::*;
    use crate::record::{How, What};

    /// When everybody took a step, in beats from the first turn's big one, with a move that begins `lead` beats before its hit.
    fn steps(held: f64, path: &[(i8, i8)], lead: f64) -> Vec<f64> {
        run(held, path, lead, None)
    }

    /// The same for who is made to run.
    fn run(held: f64, path: &[(i8, i8)], lead: f64, runs: Option<f64>) -> Vec<f64> {
        let mut fight = on_stage(&[("TUBA", (0, 0)), ("FLUTE", (6, 6))]);
        let one = fight.tape.as_ref().unwrap().beat();
        fight.holds(held);
        fight.now.sn += 1;
        fight.now.hit += 4.0;
        fight.now.runs = runs;
        let path = path.iter().map(|&(c, r)| q(&fight, c, r)).collect();
        fight.walk(1, path, lead, None);
        let all = log(&fight).iter();
        let steps = all.filter(|e| matches!(e.what, What::Move { how: How::Step, .. }));
        steps.map(|e| e.beat - one).collect()
    }

    #[test]
    fn who_comes_next_waits_until_the_stage_is_free() {
        let far = [(5, 5), (4, 4), (3, 3)];
        assert_eq!(steps(0.0, &far, 0.0), [1.0, 2.0, 3.0]);
        assert_eq!(steps(1.5, &far, 0.0), [2.0, 2.5, 3.0]);
        assert_eq!(steps(2.0, &far, 0.0), [2.5, 2.75, 3.0]);
        assert_eq!(steps(2.0, &far[..1], 0.0), [3.0], "that is early enough");
        assert_eq!(
            steps(1.75, &far, 2.0),
            [1.625, 1.75, 1.875],
            "a move that begins early does not wait"
        );
    }
    #[test]
    fn a_run_stays_on_the_notes() {
        let far = [(6, 5), (6, 4), (6, 3), (5, 3), (4, 3), (3, 3)];
        for held in [0.0, 1.25, 1.625, 2.0] {
            let steps = run(held, &far, 0.0, Some(1.0 / 3.0));
            let space = steps[1] - steps[0];
            assert!(steps[0] >= held + 0.12, "{held}: {steps:?}");
            for (i, step) in steps.iter().enumerate() {
                assert!((step - steps[0] - space * i as f64).abs() < 1e-6, "{held}: {steps:?}");
                let off = |notes: f64| ((step * notes).round() / notes - step).abs();
                assert!(off(8.0).min(off(6.0)) < 1e-6, "{held}: {steps:?}");
            }
        }
    }
}
