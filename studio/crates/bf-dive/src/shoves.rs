//! Moving somebody: pushes, pulls, throws, and a fighter's own runs and jumps.

use crate::kit::Size;
use crate::list::{Squares, best_of};
use crate::record::{Cause, How, Lay, Way, What};
use crate::stage::{At, Dir};
use crate::state::{FAR, Fight, Heads};

/// What a bumper takes off whoever is pushed into one of another side, as a share of an average hit.
const BUMPER: f64 = 0.35;

/// What stopped somebody on the way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stopper {
    /// It stands so firmly that it didn't move at all.
    Dug,
    /// The end of the floor.
    Edge,
    /// A wall, a hole, a bumper, or a live wire.
    Wall,
    /// Somebody who stood in the way.
    Fighter(usize),
}

/// How a push went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Pushed {
    /// How many squares it moved somebody.
    pub squares: u8,
    /// What stopped it before it was done.
    pub by: Option<Stopper>,
}

impl Pushed {
    /// Whether it ended in a crash, and into whom if that was somebody.
    pub fn crash(self) -> Option<Option<usize>> {
        match self.by {
            None | Some(Stopper::Dug) => None,
            Some(Stopper::Fighter(v)) => Some(Some(v)),
            Some(Stopper::Edge | Stopper::Wall) => Some(None),
        }
    }
}

impl Fight {
    /// Puts `v` on `q`, or on the nearest free square if somebody was just pushed onto that one. Nobody who is out is put
    /// anywhere.
    pub fn put(&mut self, v: usize, q: At, how: How) {
        self.get_to(v, q, how, None);
    }

    /// The same, in a way that a fighter's own move says.
    pub fn send(&mut self, v: usize, q: At, way: Way) {
        self.get_to(v, q, How::Own, Some(way));
    }

    fn get_to(&mut self, v: usize, q: At, how: How, way: Option<Way>) {
        let from = self.at(v);
        if !self.alive(v) || self.of(v).away {
            return;
        }
        self.lift(v);
        match self.room(v, q).filter(|&q| q != from) {
            Some(q) => self.settle(v, q, how, way),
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

    /// The same for several who change places at once, all of them [lifted](Fight::lift) before the first one goes. Who has
    /// left the stage meanwhile stays away, and where what the first one ran into has sent somebody, the next one gets as
    /// near as there is room.
    pub fn move_to(&mut self, v: usize, q: At, how: How) {
        if self.of(v).away {
            return;
        }
        let taken = self.who(q).is_some_and(|w| w != v && self.at(w) == q);
        let q = if taken { self.room(v, q).unwrap_or(q) } else { q };
        self.settle(v, q, how, None);
    }

    fn settle(&mut self, v: usize, q: At, how: How, way: Option<Way>) {
        let from = self.at(v);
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
        self.comes(v);
        self.has_moved(v, from, q, how);
    }

    /// All of these get to their squares at once, in ways that a fighter's own move says. Where two want the same square, or
    /// somebody else stands there, the later one gets as near as there is room.
    pub fn send_all(&mut self, all: &[(usize, At, Way)]) {
        let go = || all.iter().filter(|(v, ..)| self.alive(*v) && !self.of(*v).away);
        let go: Vec<(usize, At, Way)> = go().copied().collect();
        for &(v, ..) in &go {
            self.lift(v);
        }
        let mut went = Vec::with_capacity(go.len());
        for &(v, q, way) in &go {
            let from = self.at(v);
            let to = self.room(v, q).unwrap_or(from);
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
                self.comes(v);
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
            self.settle(v, q.unwrap_or(self.at(v)), How::Own, Some(way));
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

    /// All of `who` go to their squares at once. Whoever finds its square taken stays where it is, and so does who would
    /// get onto the square of one who stays.
    pub fn move_all(&mut self, who: Heads, to: impl Fn(usize) -> At, how: How) {
        let mut go = who.only(|v| to(v) != self.at(v));
        let taken = |go: Heads, v: usize| {
            let there = self.who(to(v));
            self.shut_to(to(v), v) || there.is_some_and(|w| !go.has(w))
        };
        while let Some(v) = go.into_iter().find(|&v| taken(go, v)) {
            go = go.only(|w| w != v);
        }
        for v in go {
            self.stand(self.at(v), None);
        }
        for v in go {
            self.move_to(v, to(v), how);
        }
    }

    /// `me` jumps to `q`, if there is such a square and it isn't there already.
    pub fn jump(&mut self, me: usize, q: Option<At>, how: How) {
        if let Some(q) = q.filter(|&q| q != self.at(me)) {
            self.put(me, q, how);
        }
    }

    /// Pushes `v` `n` squares towards `dir`: a light one flies a square further, a heavy one a square less, but at
    /// least one.
    pub fn push(&mut self, v: usize, dir: Dir, n: u8) -> Pushed {
        self.push_as(v, dir, n, How::Push)
    }

    /// The same, in the record's words `how`.
    pub fn push_as(&mut self, v: usize, dir: Dir, n: u8, how: How) -> Pushed {
        let shrunk = self.of(v).small > 0;
        let size = if shrunk { Size::Light } else { self.field.kit[v].size };
        let n = match size {
            Size::Light => n + 1,
            Size::Medium => n,
            Size::Heavy => (n - 1).max(1),
        };
        self.push_exactly(v, dir, n, how)
    }

    /// The same away from `me`.
    pub fn push_away(&mut self, me: usize, v: usize, n: u8) -> Pushed {
        self.push(v, self.toward(me, v), n)
    }

    /// Pushes `v` `n` squares towards `dir`, whatever its size, and on for as long as the floor under it is wet.
    pub fn push_exactly(&mut self, v: usize, dir: Dir, n: u8, how: How) -> Pushed {
        let mut went = Pushed { squares: 0, by: None };
        if !self.alive(v) {
            return went;
        }
        if self.of(v).dug {
            went.by = Some(Stopper::Dug);
            return went;
        }
        let mut q = self.at(v);
        let (mut bumped, mut wired) = (false, false);
        let wet = |fight: &Fight, q: At| fight.lies(q).is_some_and(|l| l.what == Lay::Wet);
        while went.squares < n || went.squares > 0 && wet(self, q) {
            let Some(next) = self.field.stage.step(q, dir) else {
                went.by = Some(Stopper::Edge);
                break;
            };
            if let Some(w) = self.who(next).filter(|&w| w != v) {
                went.by = Some(Stopper::Fighter(w));
                break;
            }
            if self.shut_to(next, v) || self.parted(q, next) {
                went.by = Some(Stopper::Wall);
                let bumper = self.board.laid[next].filter(|l| l.what == Lay::Bumper);
                bumped = bumper.is_some_and(|l| self.against(usize::from(l.by), v));
                break;
            }
            q = next;
            went.squares += 1;
            wired = self.trap(v, q).is_some_and(|(_, l)| l.what == Lay::Wire);
            if wired {
                went.by = Some(Stopper::Wall);
                break;
            }
        }
        if went.squares > 0 {
            self.put(v, q, how);
        }
        if wired {
            self.step_on(v, q);
        }
        if bumped {
            self.hurt(v, BUMPER * self.field.average, None, Cause::Bumper);
        }
        went
    }

    /// Brings `v` up to `n` squares closer to square `to`, over gaps too, and as near as it gets.
    pub fn pull(&mut self, v: usize, to: At, n: u8, how: How) {
        if !self.alive(v) || self.of(v).dug {
            return;
        }
        let from = self.at(v);
        let (mut best, mut least) = (None, f64::from(self.dist(from, to)) * 100.0);
        for q in 0..self.field.stage.n() {
            let way = self.dist(q, from);
            if way > n || q == to || !self.free(q) {
                continue;
            }
            let left = f64::from(self.dist(q, to)) * 100.0 + self.straight(q, to) * 4.0 + f64::from(way);
            if left < least {
                (best, least) = (Some(q), left);
            }
        }
        if let Some(q) = best {
            self.put(v, q, how);
        }
    }

    /// Shoves `v` one square towards `dir`, and whoever stands there along with it. Whether that worked.
    pub fn shove(&mut self, v: usize, dir: Dir) -> bool {
        self.shove_on(v, dir, Heads::new())
    }

    /// The same, with all of `behind` shoving it: who is on several squares may stand in its own way, or in theirs.
    fn shove_on(&mut self, v: usize, dir: Dir, mut behind: Heads) -> bool {
        let Some(next) = self.ahead(v, dir).filter(|&q| !self.shut_to(q, v)) else {
            return false;
        };
        if self.of(v).dug {
            return false;
        }
        behind.push(v);
        if let Some(w) = self.who(next).filter(|&w| w != v)
            && (behind.has(w) || !self.shove_on(w, dir, behind))
        {
            return false;
        }
        self.put(v, next, How::Push);
        true
    }

    /// `me` runs up to `n` squares towards `dir`, as far as the way is free; `over`: also right through everybody on it,
    /// but it never stops where somebody stands.
    pub fn dash(&mut self, me: usize, dir: Dir, n: u8, over: bool) {
        let mut q = self.at(me);
        let mut end = None;
        for _ in 0..n {
            let next = self.step(q, dir);
            let Some(next) = next.filter(|&t| !self.shut_to(t, me) && (over || self.who(t).is_none())) else {
                break;
            };
            q = next;
            if self.who(q).is_none() {
                end = Some(q);
            }
        }
        if let Some(end) = end {
            self.put(me, end, How::Dash);
        }
    }

    /// `me` drives straight on for `n` squares, one every `beats` up to the big beat: whoever is in front is hit with
    /// `share` of an average hit and shoved along.
    pub fn ram(&mut self, me: usize, dir: Dir, n: u8, beats: f64, share: f64) {
        for to_go in (0..n).rev() {
            self.later(-beats * f64::from(to_go), |fight| {
                let Some(next) = fight.ahead(me, dir).filter(|&q| !fight.shut_to(q, me)) else {
                    return;
                };
                if let Some(foe) = fight.who(next) {
                    if !fight.against(me, foe) {
                        return;
                    }
                    fight.hit(me, foe, share);
                    if fight.alive(foe) {
                        fight.shove(foe, dir);
                    }
                }
                if fight.who(next).is_none() {
                    fight.put(me, next, How::Ram);
                }
            });
        }
    }

    /// `me` and `v` change places, unless `v` stands too firmly, or one of them has left the stage.
    pub fn swap(&mut self, me: usize, v: usize) {
        if self.of(v).dug || self.of(v).away || self.of(me).away {
            return;
        }
        let (a, b) = (self.at(me), self.at(v));
        (self.of_mut(me).at, self.of_mut(v).at) = (b as u8, a as u8);
        self.stand(a, Some(v));
        self.stand(b, Some(me));
        self.note(|_| What::Swap { who: me, with: v });
        self.comes(me);
        self.comes(v);
        self.has_moved(me, a, b, How::Own);
        self.has_moved(v, b, a, How::Own);
    }

    /// Pieces of the floor change places: each of `moved` is a square and the one it gets to, and they are the same squares
    /// on both sides. Whoever stands on one rides along in `way`, however firmly it stands, and what stays on the stage
    /// there goes with it.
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
                self.comes(v);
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

    #[test]
    fn nobody_lands_on_somebody() {
        let mut fight = on_stage(&[("TENOR SAX", (0, 0)), ("TUBA", (3, 3))]);
        fight.send(0, fight.at(1), Way::flies(0.5, 1.0));
        assert_eq!(fight.apart(0, 1), 1);
        // Who is out is put nowhere any more.
        fight.now.hitting = true;
        fight.hurt(1, 1000.0, Some(0), Cause::Hit);
        let there = sq(&fight, 1);
        fight.put(1, 0, How::Push);
        assert_eq!((sq(&fight, 1), fight.who(0)), (there, None));
    }
}
