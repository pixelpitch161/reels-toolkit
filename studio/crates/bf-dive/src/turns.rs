//! The start and the end of a turn: what was only up until then, what goes off, and what hurts.

use crate::fighters::{Along, Walk};
use crate::list::best_of;
use crate::moves::Aim;
use crate::record::{Cause, Guard, How, Lay, Sign, What};
use crate::stage::{At, Dir};
use crate::state::{Fight, Kept, Row, Thing, ThingKind};

/// How often a snake squeezes, and how much harder every time.
const SQUEEZES: u8 = 3;
const HARDER: f64 = 0.16;

impl Fight {
    /// The turn of `me` starts. It may go out over that.
    pub fn start_turn(&mut self, me: usize) {
        let sn = self.now.sn;
        (self.now.beats, self.now.steps, self.now.halted) = (0, 0, false);
        self.clear_things(|t| matches!(t.kind, ThingKind::Hive { until, .. } if until <= sn));
        self.end_own_signs(me);
        self.stays_start(me);
        if let Some(rings) = self.of_mut(me).rings.take() {
            self.off(me, Sign::Sustain);
            for v in self.living() {
                self.hurt(v, f64::from(rings[v]) * 0.4, Some(me), Cause::Sustain);
            }
        }
        self.set_off_things(me);
        if self.alive(me) {
            self.suffer(me);
        }
    }

    /// What `me` had up until its next turn goes.
    fn end_own_signs(&mut self, me: usize) {
        let its = Some(me as u8);
        for mate in 0..self.field.heads {
            if self.of(mate).arch == its {
                self.of_mut(mate).arch = None;
                self.off(mate, Sign::Arch);
            }
            if self.of(mate).fog == its {
                self.of_mut(mate).fog = None;
                self.off(mate, Sign::Fog);
            }
        }
        let x = self.of_mut(me);
        (x.dug, x.hug, x.skank, x.shut) = (false, None, false, false);
        for sign in [Sign::Dug, Sign::Hug, Sign::Skank, Sign::Shut] {
            self.off(me, sign);
        }
        if self.of(me).shield == Some(Guard::Sting) {
            self.unshield(me);
        }
    }

    /// Everything that waited for this turn of `me` goes off, or ends; a snake round it squeezes.
    fn set_off_things(&mut self, me: usize) {
        for thing in std::mem::take(&mut self.things) {
            let its = usize::from(thing.by) == me;
            match thing.kind {
                _ if self.lost(&thing) => self.gone(&thing),
                _ if its && thing.kind.goes_off_at_its_turn() => self.go_off(thing),
                ThingKind::Beam { .. } | ThingKind::Buzz if its => self.gone(&thing),
                ThingKind::Coil { on, squeezed } if usize::from(on) == me => self.squeeze(me, thing, squeezed),
                _ => self.things.push(thing),
            }
        }
    }

    fn go_off(&mut self, thing: Thing) {
        let (me, share) = (usize::from(thing.by), thing.share);
        self.boom(&thing);
        match thing.kind {
            ThingKind::Pop { on } => {
                self.hit_by(me, on.into(), share, Cause::Pop);
            }
            ThingKind::Chord { on } if self.alive(on.into()) => {
                let on = usize::from(on);
                for foe in self.near_to(me, self.at(on), 1) {
                    self.hit_by(me, foe, if foe == on { share } else { share * 0.5 }, Cause::Chord);
                }
            }
            ThingKind::Pool { at } => self.burst(me, at.into(), share, Cause::Pool),
            ThingKind::Kettle { at, .. } => self.burst(me, at.into(), share, Cause::Kettle),
            ThingKind::Years { squares } => {
                for foe in self.foes(me) {
                    if squares.has(self.at(foe)) {
                        self.hit_by(me, foe, share, Cause::Years);
                    }
                }
            }
            ThingKind::Spring => {
                for foe in self.near(me, 1) {
                    self.hit_by(me, foe, share, Cause::Spring);
                    self.push_away(me, foe, 2);
                }
            }
            _ => {}
        }
    }

    /// Something of `me` hits every foe on `q` or next to it.
    fn burst(&mut self, me: usize, q: At, share: f64, from: Cause) {
        for foe in self.near_to(me, q, 1) {
            self.hit_by(me, foe, share, from);
        }
    }

    /// The snake round `me` squeezes, harder than the last time, and lets go after the third.
    fn squeeze(&mut self, me: usize, thing: Thing, squeezed: u8) {
        let by = usize::from(thing.by);
        let share = thing.share + HARDER * f64::from(squeezed);
        let d = share * self.field.average * self.field.strength[by];
        self.hurt(me, d, Some(by), Cause::Coil);
        let (on, squeezed) = (me as u8, squeezed + 1);
        if self.alive(me) && squeezed < SQUEEZES {
            let kind = ThingKind::Coil { on, squeezed };
            self.things.push(Thing { kind, ..thing });
        } else {
            self.gone(&thing);
        }
    }

    /// Fire, poison, a satellite, queens, hornets and burning floor take their share of `me`.
    fn suffer(&mut self, me: usize) {
        let x = *self.of(me);
        if x.burn > 0 {
            self.of_mut(me).burn -= 1;
            self.hurt(me, x.burn_cost, None, Cause::Burn);
            if x.burn == 1 {
                self.off(me, Sign::Burn);
            }
        }
        self.hurt(me, x.poison, Some(x.poison_by.into()), Cause::Poison);
        if x.sat > 0 {
            self.of_mut(me).sat -= 1;
            self.hurt(me, x.sat_cost, None, Cause::Sat);
            if x.sat == 1 {
                self.off(me, Sign::Sat);
            }
        }
        for v in self.living() {
            if self.of(v).queen == Some(me as u8) {
                self.hurt(me, self.of(v).queen_cost, Some(v), Cause::Queen);
            }
        }
        for thing in self.things.clone() {
            let by = usize::from(thing.by);
            if let ThingKind::Hive { at, until } = thing.kind
                && until > self.now.sn
                && self.against(me, by)
                && self.dist(at.into(), self.at(me)) <= 2
            {
                let d = thing.share * self.field.average * self.field.strength[by];
                self.hurt(me, d, Some(by), Cause::Hive);
            }
        }
        let q = self.at(me);
        if self.lies(q).is_some_and(|l| l.what == Lay::Fire) {
            self.step_on(me, q);
        }
    }

    /// `me` misses its turn: it has stopped still, and what lasts until its next turn is over ends now.
    pub fn skip_turn(&mut self, me: usize) {
        self.note(|_| What::Skip { who: me });
        self.off(me, Sign::Freeze);
        self.of_mut(me).freeze = false;
        self.wear_off(me);
        self.turn_over(me);
        self.stays_end(me);
    }

    /// The turn of `me` is over (it may have gone out on its way): what it was under wears off, and what goes on for a
    /// while goes on.
    pub fn end_turn(&mut self, me: usize) {
        let hit = self.of(me).hit;
        if self.alive(me) {
            self.wear_off(me);
            self.turn_over(me);
        }
        if hit {
            self.end_kept(me, self.now.sn);
        }
        self.go_on(me);
        self.busy = false;
        self.stays_end(me);
    }

    /// `me` waits one turn less for its LV2 and LV3.
    fn turn_over(&mut self, me: usize) {
        if let Some(tape) = &mut self.tape {
            tape.lights.turn_over(tape.beat(), me);
        }
    }

    /// What `me` was under on this turn wears off, but not what waits for its next hit when it hasn't hit anybody.
    fn wear_off(&mut self, me: usize) {
        let x = self.of_mut(me);
        let waits = !std::mem::take(&mut x.hit);
        if x.weak < 1.0 && !(waits && x.weak_waits) {
            if x.weak_for > 1 {
                x.weak_for -= 1;
            } else {
                (x.weak, x.weak_for) = (1.0, 0);
            }
        }
        // What was meant for its next turn is up for that one now.
        let next = std::mem::replace(&mut x.next, 1.0);
        let stays = waits && x.strong_waits && x.strong > next;
        if !stays {
            // (what was set up for a later hit on this turn still waits)
            x.strong_waits &= next > 1.0;
            x.strong = next;
        }
        for turns in [&mut x.hot, &mut x.record, &mut x.small, &mut x.stuck, &mut x.mute] {
            *turns = turns.saturating_sub(1);
        }
        if x.paid {
            (x.bank, x.paid) = (0.0, false);
        }
        (x.hat, x.slow, x.scared) = (false, false, None);

        (x.shiver, x.since) = (0.0, 0);
        let x = *self.of(me);
        let over = [
            (Sign::Weak, x.weak == 1.0),
            (Sign::Strong, true),
            (Sign::Next, x.strong == 1.0),
            (Sign::Hot, x.hot == 0),
            (Sign::Record, x.record == 0),
            (Sign::Small, x.small == 0),
            (Sign::Stuck, x.stuck == 0),
            (Sign::Mute, x.mute < 2),
            (Sign::Hat, true),
            (Sign::Slow, true),
            (Sign::Scared, true),
            (Sign::Shiver, true),
        ];
        for (sign, _) in over.into_iter().filter(|&(_, over)| over) {
            self.off(me, sign);
        }
    }

    /// Spotlights, cables and doubled hits of `me` that began before turn `sn` end.
    fn end_kept(&mut self, me: usize, sn: u16) {
        if self.of(me).flam.is_some_and(|since| since < sn) {
            self.of_mut(me).flam = None;
            self.off(me, Sign::Flam);
        }
        let its = |kept: Kept| usize::from(kept.by) == me && kept.sn < sn;
        for v in 0..self.field.heads {
            if self.of(v).mark.is_some_and(its) {
                self.of_mut(v).mark = None;
                self.off(v, Sign::Mark);
            }
            if self.of(v).cable.is_some_and(|c| its(c.kept)) {
                self.of_mut(v).cable = None;
            }
        }
        self.unplugged();
    }

    /// After the turn of `me`: echoes come back, and what others have going goes on.
    fn go_on(&mut self, me: usize) {
        for mut thing in std::mem::take(&mut self.things) {
            let (by, share) = (usize::from(thing.by), thing.share);
            if self.lost(&thing) {
                self.gone(&thing);
                continue;
            }
            if let ThingKind::Echo { row, until } = thing.kind {
                if until > self.now.sn {
                    self.things.push(thing);
                } else {
                    self.echo(&thing, row);
                }
                continue;
            }
            if by != me && self.alive(by) {
                match &mut thing.kind {
                    ThingKind::Beam { row } => {
                        for foe in self.foes(by) {
                            if row.has(self.at(foe)) {
                                self.hit_by(by, foe, share, Cause::Beam);
                            }
                        }
                    }
                    ThingKind::Buzz => {
                        for foe in self.near(by, 2) {
                            self.hit_by(by, foe, share, Cause::Buzz);
                        }
                    }
                    ThingKind::Spout { at, .. } => *at = self.wander(by, (*at).into(), share) as u8,
                    _ => {}
                }
            }
            if self.is_over(&thing) {
                self.gone(&thing);
            } else {
                self.things.push(thing);
            }
        }
    }

    /// Whether nothing comes of a thing any more.
    pub fn is_over(&self, thing: &Thing) -> bool {
        let time_up = match thing.kind {
            ThingKind::Hive { until, .. } | ThingKind::Spout { until, .. } => until <= self.now.sn,
            _ => false,
        };
        time_up || self.lost(thing)
    }

    /// Whether the fighter who set a thing up is out, or the one it sits on.
    pub fn lost(&self, thing: &Thing) -> bool {
        !self.alive(thing.by.into()) || thing.kind.on().is_some_and(|v| !self.alive(v))
    }

    fn echo(&mut self, thing: &Thing, row: Option<Row>) {
        let by = usize::from(thing.by);
        self.boom(thing);
        if !self.alive(by) {
            return;
        }
        for foe in self.foes(by) {
            if row.is_none_or(|r| r.has(self.at(foe))) {
                self.hit_by(by, foe, thing.share, Cause::Echo);
            }
        }
    }

    /// The waterspout of `by` at `q` goes up to two squares after the nearest foe and whirls it if it gets there; where
    /// it is then.
    fn wander(&mut self, by: usize, mut q: At, share: f64) -> At {
        let nearest = self.foes(by).into_iter().min_by_key(|&v| self.dist(q, self.at(v)));
        let Some(foe) = nearest else { return q };
        let to = self.at(foe);
        for _ in 0..2 {
            let around = Dir::ALL.into_iter().filter_map(|dir| self.field.stage.step(q, dir));
            let next = best_of(around, |t| -f64::from(self.dist(t, to)) - 0.01 * self.straight(t, to));
            q = next.filter(|&t| self.dist(t, to) < self.dist(q, to)).unwrap_or(q);
        }
        self.note(|f| What::Spout { by, sq: f.sq(q) });
        if self.dist(q, to) <= 1 {
            self.hit_by(by, foe, share, Cause::Spout);
        }
        q
    }

    /// Whether who is walking just now walks right through everybody.
    fn passes(&self) -> bool {
        let ghost = |v: usize| self.field.kit[v].ghost || self.limits(v, 0).through;
        self.now.through || self.now.walks.map(usize::from).is_some_and(ghost)
    }

    /// `me` walks along `path`, and whatever lies there hurts it at every step: one step a beat up to the beat before its
    /// hit, or two a beat for who walks further than three squares, and a bit closer together than that for six. With a move
    /// that begins `lead` beats before its hit it has arrived by then, in even steps, as long ones as there is time for.
    /// `goes_along` happens on every step. The beats go by meanwhile for what stays on the stage. How many steps it gets:
    /// its walk is over when it goes out on its way, or when something stops it, sends it elsewhere or gets in its way.
    pub fn walk(&mut self, me: usize, path: Row, lead: f64, goes_along: Option<(Along, Aim)>) -> u8 {
        let (n, t) = (path.len(), self.now.hit);
        (self.now.start, self.now.path, self.now.steps) = (self.of(me).at, Row::new(), 0);
        if n == 0 {
            return 0;
        }
        // (more than five begin with the turn, too)
        let space = match n {
            0..=3 => 1.0,
            4 | 5 => 0.5,
            _ => 2.0 / (n - 1) as f64,
        };
        let (mut last, mut space) = (t - 1.0, space);
        let mut off_beat = t - 0.5;
        if lead > 0.0 {
            let fits = |space: &f64| space * n as f64 <= 3.0 - lead;
            space = [1.0, 0.5, 0.25].into_iter().find(fits).unwrap_or(0.125);
            last = t - lead - space;
            off_beat = last + space / 2.0;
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
            self.lift(me);
            self.of_mut(me).at = q as u8;
            self.of_mut(me).also.remove(q);
            // (who walks right through others is on their square for a step)
            if self.who(q).is_none() {
                self.stand(q, Some(me));
            }
            self.now.path.push(q);
            self.now.steps += 1;
            self.note(|f| What::Move {
                who: me,
                to: f.sq(q),
                how: How::Step,
                way: None,
            });
            self.step_on(me, q);
            self.hurt(me, self.of(me).shiver, None, Cause::Shiver);
            self.comes(me);
            self.has_moved(me, from, q, How::Step);
            if let Some((along, aim)) = goes_along.filter(|_| self.alive(me)) {
                along(self, me, aim, from, q);
            }
        }
        self.now.walks = None;
        let steps = self.now.steps;
        if !self.alive(me) {
            self.lift(me);
            return steps;
        }
        // (stopped on somebody's square, it makes room)
        if self.who(self.at(me)) != Some(me) && !self.of(me).away {
            self.put(me, self.at(me), How::Push);
        }
        // Who plays between the beats hits whoever comes next to it.
        self.set_time(off_beat);
        for foe in self.foes(me) {
            if self.of(foe).skank && self.apart(me, foe) <= 1 {
                self.hit_by(foe, me, 0.5, Cause::Skank);
            }
        }
        steps
    }

    /// Its ability done, `me` runs on for as many squares as it still can, to where it is safest.
    pub fn run_on(&mut self, me: usize, t: f64) {
        let most = self.field.runs_on[me];
        // (who can either walk or hit has hit)
        if most == 0 || !self.alive(me) || self.limits(me, most).either {
            return;
        }
        let (walks, danger) = (self.walks(me, most, Walk::USUAL), self.danger(me));
        let safe = |q: At| {
            let cost = walks.cost[q] / self.field.average;
            -f64::from(danger[q]) - cost - 0.05 * f64::from(walks.steps[q])
        };
        let end = best_of(walks.ends, safe).unwrap_or(self.at(me));
        for (i, q) in walks.path(end).into_iter().enumerate() {
            self.set_time(t + 0.5 * (i + 1) as f64);
            self.put(me, q, How::Step);
            self.step_on(me, q);
            self.hurt(me, self.of(me).shiver, None, Cause::Shiver);
            if !self.alive(me) {
                break;
            }
        }
        self.set_time(t);
    }
}
