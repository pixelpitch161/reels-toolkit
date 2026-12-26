//! Moving somebody: out of the way, wherever a move sends it, off the stage and back, and along with the floor.

use crate::list::{Squares, best_of};
use crate::record::{How, Way, What};
use crate::stage::{At, Dir};
use crate::state::{FAR, Fight};

impl Fight {
    /// Pushes `v` onto `q`, or onto the nearest free square if there is no room on that one. Nobody who is out gets
    /// anywhere.
    pub fn put(&mut self, v: usize, q: At) {
        self.get_to(v, q, None);
    }

    /// The same, in the way that a fighter's move says.
    pub fn send(&mut self, v: usize, q: At, way: Way) {
        self.get_to(v, q, Some(way));
    }

    fn get_to(&mut self, v: usize, q: At, way: Option<Way>) {
        let from = self.at(v);
        if !self.alive(v) || self.of(v).away {
            return;
        }
        self.lift(v);
        match self.room(v, q).filter(|&q| q != from) {
            Some(q) => self.settle(v, q, way),
            None => self.stand(from, Some(v)),
        }
    }

    /// Takes `v` off its square, if that is its own: who walks right through others is on theirs for a step.
    pub fn lift(&mut self, v: usize) {
        if self.who(self.at(v)) == Some(v) {
            self.stand(self.at(v), None);
        }
    }

    /// `q`, or the nearest square to it where there is room for `v`.
    fn room(&self, v: usize, q: At) -> Option<At> {
        let its_own = |t: At| self.of(v).also.has(t) && !self.shut_to(t, v);
        if self.free(q) || its_own(q) {
            return Some(q);
        }
        let near = |t: At| -self.straight(t, q);
        let inside = best_of(self.spots(q, FAR), near);
        // (nobody is left in the middle of what has come up on its square, even if there is no room on this side of a fence)
        let anywhere = || (0..self.field.stage.n()).filter(|&t| self.free(t));
        inside.or_else(|| best_of(anywhere().filter(|_| self.shut(self.at(v))), near))
    }

    /// `v` is on `q` from now on (no `way`: it was pushed there).
    fn settle(&mut self, v: usize, q: At, way: Option<Way>) {
        let from = self.at(v);
        let how = if way.is_some() { How::Own } else { How::Push };
        // (who is on several squares gives one up to somebody who gets there)
        if let Some(w) = self.who(q).filter(|&w| w != v && self.at(w) != q) {
            self.of_mut(w).also.remove(q);
        }
        let x = self.of_mut(v);
        x.at = q as u8;
        x.also.remove(q);
        self.stand(q, Some(v));
        self.note(|f| What::Move {
            who: v,
            to: f.sq(q),
            how,
            way,
        });
        self.has_moved(v, from, q, how);
    }

    /// All of these get to their squares at once, in the ways that a fighter's move says. Where two want the same
    /// square, or somebody else stands there, the later one gets as near as there is room.
    pub fn send_all(&mut self, all: &[(usize, At, Way)]) {
        let go = || all.iter().filter(|(v, ..)| self.alive(*v) && !self.of(*v).away);
        let go: Vec<(usize, At, Way)> = go().copied().collect();
        for &(v, ..) in &go {
            self.lift(v);
        }
        let mut went = Vec::with_capacity(go.len());
        for &(v, q, way) in &go {
            let from = self.at(v);
            // (somebody may have got to where it stood, and there is no room on this side of a fence)
            let to = self.room(v, q).unwrap_or_else(|| {
                let free = (0..self.field.stage.n()).filter(|&t| self.free(t));
                best_of(free, |t| -self.straight(t, from)).unwrap_or(from)
            });
            self.of_mut(v).at = to as u8;
            self.of_mut(v).also.remove(to);
            self.stand(to, Some(v));
            if to != from {
                went.push((v, from, to, way));
            }
        }
        for &(v, _, to, way) in &went {
            self.note(|f| What::Move {
                who: v,
                to: f.sq(to),
                how: How::Own,
                way: Some(way),
            });
        }
        for (v, from, to, _) in went {
            // (what the first one ran into may have sent the next one on)
            if self.at(v) == to {
                self.has_moved(v, from, to, How::Own);
            }
        }
    }

    /// `v` leaves the stage for a while: nobody finds it there until it is [back](Fight::back).
    pub fn leave(&mut self, v: usize) {
        if self.alive(v) && !self.of(v).away {
            self.spread(v, Squares::NONE);
            self.lift(v);
            self.of_mut(v).away = true;
        }
    }

    /// `v` is back on the stage, on `q` or as near as there is room.
    pub fn back(&mut self, v: usize, q: At, way: Way) {
        if self.alive(v) && self.of(v).away {
            self.of_mut(v).away = false;
            // (there is always room somewhere: a stage has more squares than fighters)
            let q = self
                .room(v, q)
                .or_else(|| (0..self.field.stage.n()).find(|&t| self.free(t)));
            self.settle(v, q.unwrap_or(self.at(v)), Some(way));
        }
    }

    /// The body of `v` is on these squares too, as far as nobody else stands there: hits on one of them hit it. They stay
    /// where they are when `v` moves on. (Who has left the stage for a while is on none.)
    pub fn spread(&mut self, v: usize, squares: Squares) {
        let squares = if self.of(v).away { Squares::NONE } else { squares };
        for q in self.of(v).also {
            if self.who(q) == Some(v) {
                self.stand(q, None);
            }
        }
        let also: Squares = squares.filter(|&q| q != self.at(v) && self.who(q).is_none()).collect();
        for q in also {
            self.stand(q, Some(v));
        }
        self.of_mut(v).also = also;
    }

    /// Pieces of the floor change places: each of `moved` is a square and the one it gets to, and they are the same squares
    /// on both sides. Whoever stands on one rides along in `way`, and what stays on the stage there goes with it.
    pub fn carry(&mut self, moved: &[(At, At)], way: Way) {
        let to = |q: At| moved.iter().find(|m| m.0 == q).map_or(q, |m| m.1);
        let old = self.board.who;
        for &(a, b) in moved {
            self.board.who[b] = old[a];
        }
        let mut went = Vec::new();
        for v in self.there() {
            let from = self.at(v);
            let x = self.of_mut(v);
            (x.at, x.also) = (to(from) as u8, x.also.map(to).collect());
            if to(from) != from {
                went.push((v, from));
            }
        }
        self.carry_stays(moved, if way.lands { 0.0 } else { way.beats });
        for &(v, from) in &went {
            self.note(|f| What::Move {
                who: v,
                to: f.sq(to(from)),
                how: How::Own,
                way: Some(way),
            });
        }
        for (v, from) in went {
            // (what the first one ran into may have sent the next one on)
            if self.at(v) == to(from) {
                self.has_moved(v, from, to(from), How::Own);
            }
        }
    }

    /// The free square next to `q` that lies most towards `dir` from it.
    pub fn beside_towards(&self, q: At, dir: Dir) -> Option<At> {
        best_of(self.spots(q, 1), |t| {
            -f64::from(self.field.stage.dir_to(q, t).apart(dir))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fighters::testing::{on_stage, sq};
    use crate::record::Cause;

    #[test]
    fn nobody_lands_on_somebody() {
        let mut fight = on_stage(&[("TENOR SAX", (0, 0)), ("TUBA", (3, 3))]);
        fight.send(0, fight.at(1), Way::flies(0.5, 1.0));
        assert_eq!(fight.apart(0, 1), 1);
        // Who is out is put nowhere any more.
        fight.now.hitting = true;
        fight.hurt(1, 1000.0, 0, Cause::Hit);
        let there = sq(&fight, 1);
        fight.put(1, 0);
        assert_eq!((sq(&fight, 1), fight.who(0)), (there, None));
    }
}
