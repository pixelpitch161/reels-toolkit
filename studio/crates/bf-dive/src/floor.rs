//! The floor: walls that shoot up, holes, and everything that lies about and hurts whoever steps on it.

use crate::list::{List, Squares, best_of};
use crate::record::{Cause, How, Lay, What};
use crate::stage::{At, Dir};
use crate::state::{FAR, Fight, Laid, SQUARES};

/// What a step on something costs, as a share of an average hit of whoever laid it.
const fn cost(what: Lay) -> f64 {
    match what {
        Lay::Fire | Lay::String => 0.3,
        Lay::Glass => 0.17,
        Lay::Wire => 0.35,
        Lay::Bar => 0.2,
        // (nobody steps on a bumper: it hurts whoever is pushed into it)
        Lay::Wet | Lay::Bumper => 0.0,
    }
}

/// How the record calls that.
const fn cause(what: Lay) -> Cause {
    match what {
        Lay::Fire => Cause::Fire,
        Lay::Glass => Cause::Glass,
        Lay::Wire => Cause::Wire,
        Lay::String => Cause::String,
        Lay::Bar => Cause::Bar,
        Lay::Wet | Lay::Bumper => Cause::Bumper,
    }
}

impl Fight {
    /// The turn that comes `n` rounds after this one: a round is one turn of everybody still in the fight.
    pub fn rounds(&self, n: u16) -> u16 {
        self.now.sn + n * self.round()
    }

    /// How many turns a round has.
    pub fn round(&self) -> u16 {
        self.living().len().max(2) as u16
    }

    /// What hurts `me` when it steps on `q`: how much, and what lies there.
    pub fn trap(&self, me: usize, q: At) -> Option<(f64, Laid)> {
        let there = self
            .lies(q)
            .filter(|l| l.what != Lay::Wet && self.against(me, usize::from(l.by)))?;
        let by = self.field.strength[usize::from(there.by)];
        Some((cost(there.what) * self.field.average * by, there))
    }

    /// What lies on `q` hurts `me`.
    pub fn step_on(&mut self, me: usize, q: At) {
        if let Some((d, there)) = self.trap(me, q) {
            self.hurt(me, d, Some(usize::from(there.by)), cause(there.what));
        }
    }

    /// `me` puts up walls for two rounds, wherever nobody stands.
    pub fn wall(&mut self, me: usize, squares: impl IntoIterator<Item = At>) {
        let until = self.rounds(2);
        let mut up = Vec::new();
        for q in squares {
            if self.who(q).is_none() {
                self.board.wall[q] = until;
                if self.is_real() {
                    up.push(self.field.sq(q));
                }
            }
        }
        if !up.is_empty() {
            self.note(|_| What::Wall {
                by: me,
                sq: up,
                until: until.into(),
            });
        }
    }

    /// `me` lays something on squares for `n` rounds; not where the floor is broken or a wall stands, and no bumper
    /// under somebody.
    pub fn lay(&mut self, me: usize, what: Lay, squares: impl IntoIterator<Item = At>, n: u16) {
        let until = self.rounds(n);
        let mut there = Vec::new();
        for q in squares {
            if self.broken(q) || self.walled(q) || what == Lay::Bumper && self.who(q).is_some() {
                continue;
            }
            self.board.laid[q] = Some(Laid {
                what,
                by: me as u8,
                until,
            });
            if self.is_real() {
                there.push(self.field.sq(q));
            }
        }
        if !there.is_empty() {
            self.note(|_| What::Lay {
                by: me,
                what,
                sq: there,
                until: until.into(),
            });
        }
    }

    /// What lies on `q` is gone before its time.
    pub fn clear(&mut self, q: At) {
        self.board.laid[q] = None;
        self.note(|f| What::Clear { sq: vec![f.sq(q)] });
    }

    /// `me` breaks the floor at `q` for `n` rounds (two, if a longer hole would cut the stage in two). Whoever stands
    /// there is pushed off towards `dir`, or wherever there is room; without any, the floor holds.
    pub fn hole(&mut self, me: usize, q: At, dir: Dir, n: u16) {
        let n = if n > 2 && self.cuts(q) { 2 } else { n };
        if let Some(v) = self.who(q) {
            self.push_exactly(v, dir, 1, How::Push);
            // (something may have sent it back at once)
            if self.who(q) == Some(v) {
                let room = best_of(self.spots(q, 1), |t| -self.straight(t, q));
                let Some(room) = room else { return };
                self.put(v, room, How::Push);
            }
            if self.who(q).is_some() {
                return;
            }
        }
        let until = self.rounds(n);
        self.board.hole[q] = until;
        self.board.laid[q] = None;
        self.note(|f| What::Hole {
            by: me,
            sq: f.sq(q),
            until: until.into(),
        });
    }

    /// The next square on the shortest way over the floor from `from` to the nearest of `to`, for something that walks by
    /// itself: round everything that nobody gets onto, and round `avoid`. Of ways as short, the one that keeps nearest to
    /// it. None when it is there already, or when no way leads there.
    pub fn next_on_way(&self, from: At, to: Squares, avoid: Squares) -> Option<At> {
        let mut steps = [FAR; SQUARES];
        let mut line = List::<SQUARES>::new();
        for q in to {
            steps[q] = 0;
            line.push(q);
        }
        let mut i = 0;
        while let Some(s) = line.get(i) {
            i += 1;
            for t in Dir::ALL.into_iter().filter_map(|dir| self.step(s, dir)) {
                if steps[t] == FAR && (t == from || !self.shut(t) && !avoid.has(t)) {
                    steps[t] = steps[s] + 1;
                    line.push(t);
                }
            }
        }
        let left = steps[from];
        let next = Dir::ALL.into_iter().filter_map(|dir| self.step(from, dir));
        let next = next.filter(|&t| left != FAR && steps[t] < left);
        let far = |t: At| to.map(|q| self.straight(t, q)).fold(f64::INFINITY, f64::min);
        best_of(next, |t| -far(t))
    }

    /// Whether a hole at `q`, with the others that stay for long, would cut the stage in two.
    fn cuts(&self, q: At) -> bool {
        let long = self.rounds(2);
        let gone = |t: At| t == q || self.board.hole[t] > long;
        let stage = &self.field.stage;
        let mut floor: Squares = (0..stage.n()).filter(|&t| !gone(t)).collect();
        let Some(first) = floor.next() else { return true };
        let steps = stage.walk_from(first, gone);
        floor.any(|t| steps[t].is_none())
    }
}
