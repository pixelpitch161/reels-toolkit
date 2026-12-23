//! What all 49 fighters do with their moves.
//!
//! Every family has a table from a fighter to its ability, LV2, LV3 and LOW, and one function a move, named after it.
//! What a move does stands in plain words in [`crate::kits`]; the functions hold its numbers. Shares are parts of an
//! average hit, and `me` is the fighter who plays the move. A hit, a push or a sign does nothing to somebody who is out,
//! so the moves only ask about that where it changes something else.

mod brass;
mod drums;
mod keys;
mod saxes;
mod strings;
mod woodwinds;

use crate::kit::Slot;
use crate::list::Squares;
use crate::record::What;
use crate::stage::{At, Dir};
use crate::state::{Fight, HEADS, Heads, Line, Row};

/// Whom or what a move is aimed at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Aim {
    /// Nobody in particular.
    All,
    /// Nobody at all: only the part that helps its own side is played.
    Nobody,
    /// A fighter.
    Foe(usize),
    /// A direction.
    Way(Dir),
    /// A square.
    Square(At),
    /// A square in a direction, so many squares away.
    Far(Dir, u8),
    /// A direction, and another one after bouncing off the edge.
    Bounce(Dir, Dir),
    /// Several directions at once.
    Ways([bool; 8]),
    /// A fighter, and the way to go with it.
    Dance(usize, Dir),
    /// A fighter, and a square.
    At(usize, At),
    /// Two fighters.
    Pair(usize, usize),
    /// Two squares.
    Spots(At, At),
}

/// A move: what it can be aimed at from where its fighter stands, and what it does.
#[derive(Clone, Copy)]
pub(crate) enum Act {
    /// It is aimed at nobody in particular, and can be played when the first function says so.
    All(fn(&Fight, usize) -> bool, fn(&mut Fight, usize)),
    /// It is aimed at one of these fighters.
    Foe(fn(&Fight, usize) -> Heads, fn(&mut Fight, usize, usize)),
    /// It is aimed in one of the directions that the first function likes.
    Way(fn(&Fight, usize, Dir) -> bool, fn(&mut Fight, usize, Dir)),
    /// It is aimed at one of these squares.
    Square(fn(&Fight, usize) -> Vec<At>, fn(&mut Fight, usize, At)),
    /// It is aimed in a way of its own.
    Own(fn(&Fight, usize) -> Vec<Aim>, fn(&mut Fight, usize, Aim)),
    /// It protects or helps its own side, and then comes the fighter's ability, if that reaches anybody.
    Guard(fn(&mut Fight, usize)),
    /// It is the last special of another side, played back.
    Copy,
}

impl Act {
    /// Everything it can be aimed at now.
    pub fn aims(&self, fight: &Fight, me: usize) -> Vec<Aim> {
        match *self {
            Act::All(now, _) if now(fight, me) => vec![Aim::All],
            Act::All(..) => Vec::new(),
            Act::Foe(whom, _) => whom(fight, me).into_iter().map(Aim::Foe).collect(),
            Act::Way(there, _) => {
                let ways = Dir::ALL.into_iter().filter(|&dir| there(fight, me, dir));
                ways.map(Aim::Way).collect()
            }
            Act::Square(which, _) => which(fight, me).into_iter().map(Aim::Square).collect(),
            Act::Own(aims, _) => aims(fight, me),
            Act::Guard(help) => {
                // (it may be somewhere else after the first part)
                let mut then = fight.imagined();
                help(&mut then, me);
                let aims = then.act(me, Slot::Ability).aims(&then, me);
                if aims.is_empty() { vec![Aim::Nobody] } else { aims }
            }
            Act::Copy => fight.heard().map_or_else(Vec::new, |act| act.aims(fight, me)),
        }
    }

    /// `me` plays it, aimed at `aim`, one of its [`Act::aims`].
    pub fn play(&self, fight: &mut Fight, me: usize, aim: Aim) {
        match (*self, aim) {
            (Act::All(_, play), Aim::All) => play(fight, me),
            (Act::Foe(_, play), Aim::Foe(foe)) => play(fight, me, foe),
            (Act::Way(_, play), Aim::Way(dir)) => play(fight, me, dir),
            (Act::Square(_, play), Aim::Square(q)) => play(fight, me, q),
            (Act::Own(_, play), aim) => play(fight, me, aim),
            (Act::Guard(help), aim) => {
                help(fight, me);
                if aim != Aim::Nobody {
                    fight.act(me, Slot::Ability).play(fight, me, aim);
                }
            }
            (Act::Copy, aim) => {
                if let (Some(act), Some((of, slot))) = (fight.heard(), fight.now.heard) {
                    fight.note(|_| What::Copy { who: me, of, slot });
                    act.play(fight, me, aim);
                }
            }
            (_, aim) => unreachable!("{aim:?} is an aim of another move"),
        }
    }
}

/// The four moves of a fighter, by its roster key.
pub(crate) fn acts(key: &str) -> [Act; 4] {
    let families = [
        brass::acts,
        woodwinds::acts,
        saxes::acts,
        strings::acts,
        drums::acts,
        keys::acts,
    ];
    let acts = families.into_iter().find_map(|family| family(key));
    acts.unwrap_or_else(|| panic!("{key} is a fighter with moves"))
}

/// How many squares a fighter may still walk after its ability: only one of them can.
pub(crate) fn runs_on(key: &str) -> u8 {
    if key == "SOPRILLO SAX" { 2 } else { 0 }
}

/// How many beats before the big one a fighter's move begins to hit, or to take it along, when it has walked `steps`
/// squares first: by then it has to have arrived.
fn lead(key: &str, slot: Slot, steps: u8) -> f64 {
    match (key, slot) {
        // (Walking bass: a beat for every step it has left)
        ("CONTRABASS", Slot::Ability) => f64::from(3_u8.saturating_sub(steps)),
        ("CONTRABASS", Slot::Lv3) => 2.5,
        ("DRUMS" | "TENOR SAX" | "ACCORDION", Slot::Lv2)
        | ("CONTRABASS CLARINET", Slot::Lv3)
        | ("ENGLISH HORN" | "ORGAN", Slot::Low) => 2.0,
        ("BARITONE HORN", Slot::Low) => 1.25,
        // (the strings pull it back first)
        ("BASS GUITAR", Slot::Low) => 1.0,
        // (they take all the time there is, or all but the first beat for who has to walk in that)
        ("BASSOON", Slot::Lv2 | Slot::Low) => 2.0,
        _ => 0.0,
    }
}

// ---- what many moves have in common

/// Further than any row goes, for who is pushed or pulled as far as it gets.
const ACROSS: u8 = 12;

/// Who had its turn so far in a move that goes from one to the other.
#[derive(Default)]
struct Round {
    had: [u8; HEADS],
    last: Option<usize>,
}

impl Round {
    /// The next one of `among`: the first of those who had the fewest so far, and another one than the last if it can.
    fn next(&mut self, among: Heads) -> Option<usize> {
        let next = among.into_iter().min_by_key(|&v| (self.had[v], self.last == Some(v)))?;
        self.had[next] += 1;
        self.last = Some(next);
        Some(next)
    }
}

/// Such a move can always be played.
pub(crate) fn always(_: &Fight, _: usize) -> bool {
    true
}

/// Such a move goes in one of the four straight directions, whoever is there.
fn straight_on(_: &Fight, _: usize, dir: Dir) -> bool {
    !dir.slant()
}

impl Fight {
    /// A move of `me`.
    pub fn act(&self, me: usize, slot: Slot) -> Act {
        self.field.acts[me][slot as usize]
    }

    /// `me` plays its move in `slot`, aimed at `aim`, up to where it goes out over that, if it does.
    pub fn play(&mut self, me: usize, slot: Slot, aim: Aim) {
        self.now.hitting = true;
        self.act(me, slot).play(self, me, aim);
        self.now.hitting = false;
        self.take_back();
    }

    /// Whose move `me` plays with the one in its `slot`: its own, or the one it plays back.
    fn really(&self, me: usize, slot: Slot) -> (usize, Slot) {
        match self.act(me, slot) {
            Act::Copy => self.now.heard.unwrap_or((me, slot)),
            _ => (me, slot),
        }
    }

    /// How many beats before the big one the move of `me` in `slot` begins, when it has walked `steps` squares first.
    pub fn lead(&self, me: usize, slot: Slot, steps: u8) -> f64 {
        let (whose, slot) = self.really(me, slot);
        match self.field.moves[whose] {
            Some(moves) => (moves.lead)(slot, steps),
            None => lead(self.field.kit[whose].key, slot, steps),
        }
    }

    /// Whether `me` has to stand still for its move in `slot`.
    pub fn still(&self, me: usize, slot: Slot) -> bool {
        let (whose, really) = self.really(me, slot);
        self.field.kit[whose].mv(really).still
    }

    /// The last special of the other sides, for who can play it back.
    fn heard(&self) -> Option<Act> {
        self.now.heard.map(|(whose, slot)| self.act(whose, slot))
    }

    /// Whether a foe is within `r` squares of `me`.
    fn any_near(&self, me: usize, r: u8) -> bool {
        !self.near(me, r).is_empty()
    }

    /// Whether a foe is in the row towards `dir`.
    fn any_in_row(&self, me: usize, dir: Dir, line: Line) -> bool {
        !self.in_row(me, dir, line).is_empty()
    }

    /// Writes down the squares a move runs along.
    fn show_row(&mut self, me: usize, dir: Dir, squares: impl IntoIterator<Item = At>, bend: Option<usize>) {
        self.note(|f| What::Row {
            who: me,
            dir,
            sq: f.sqs(squares),
            bend,
        });
    }

    /// Writes down that something lands on `q` and reaches `r` squares round it.
    fn show_landing(&mut self, me: usize, q: At, r: u8) {
        self.note(|f| What::Land {
            who: me,
            sq: f.sq(q),
            r,
        });
    }

    /// Writes down how many notes, taps or pipes this turn has.
    fn show_taps(&mut self, me: usize, n: u8) {
        self.note(|_| What::Taps { who: me, n });
    }

    /// Shows a row and says which foes are in it, the first of them first.
    fn down_the_row(&mut self, me: usize, dir: Dir, line: Line) -> Heads {
        let row = self.row(self.at(me), dir, line);
        self.show_row(me, dir, row, None);
        self.in_row(me, dir, line)
    }

    /// The same for three rows next to each other, `len` squares far (`both`: the other way too), the furthest foe
    /// first.
    fn down_three_rows(&mut self, me: usize, dir: Dir, len: u8, both: bool) -> Heads {
        let rows = self.three_rows(me, dir, len, both);
        self.show_row(me, dir, rows, None);
        self.in_three_rows(me, dir, len, both).reversed()
    }

    /// The squares worth throwing something at that reaches `r` squares round it, `least` to `most` squares away:
    /// foe by foe, those from where it reaches one.
    fn throws(&self, me: usize, least: u8, most: u8, r: u8) -> Vec<At> {
        let from = self.at(me);
        let mut seen = Squares::default();
        let mut all = Vec::new();
        for foe in self.foes(me) {
            for q in 0..self.field.stage.n() {
                let far = self.dist(from, q);
                if self.dist(q, self.at(foe)) <= r && far >= least && far <= most && !seen.has(q) {
                    seen.add(q);
                    all.push(q);
                }
            }
        }
        all
    }

    /// `me` hits `foe` with the first of `shares`, then the nearest one within `reach` squares of it that it hasn't been
    /// to with the next, and so on; whoever still stands gets `then` too. Everyone it has been to, in order.
    fn chain(&mut self, me: usize, foe: usize, reach: u8, shares: &[f64], then: impl Fn(&mut Fight, usize)) -> Heads {
        let mut been = Heads::new();
        let mut way = Row::new();
        way.push(self.at(me));
        let mut next = Some(foe);
        for &share in shares {
            let Some(foe) = next else { break };
            let q = self.at(foe);
            been.push(foe);
            way.push(q);
            self.hit(me, foe, share);
            if self.alive(foe) {
                then(self, foe);
            }
            next = self.near_to(me, q, reach).only(|v| !been.has(v)).first();
        }
        self.note(|f| What::Chain {
            who: me,
            sq: f.sqs(way),
        });
        been
    }

    /// Shares `n` hits out among `foes`, one every `beats`, for as long as one of them stands. `hit` gets whom, and the
    /// how manieth hit it is, from 0.
    fn share_out(&mut self, foes: Heads, n: u8, beats: f64, hit: impl Fn(&mut Fight, usize, u8)) {
        for i in 0..n {
            let standing = foes.only(|v| self.alive(v));
            let Some(foe) = standing.get(usize::from(i) % standing.len().max(1)) else {
                return;
            };
            self.later(beats * f64::from(i), |fight| hit(fight, foe, i));
        }
    }

    /// Plays `act` once more, `beats` later, aimed where it hurts most then.
    fn again(&mut self, me: usize, act: &Act, beats: f64) {
        self.later(beats, |fight| {
            if let Some(aim) = fight.best_aim(me, act) {
                act.play(fight, me, aim);
            }
        });
    }

    /// The aim of `act` that takes the most health off the other sides, a knock-out counting as one more average hit.
    fn best_aim(&self, me: usize, act: &Act) -> Option<Aim> {
        let mut tried = self.imagined();
        let (mut best, mut most) = (None, 0.0);
        for aim in act.aims(self, me) {
            tried.think_again(self);
            act.play(&mut tried, me, aim);
            tried.take_back();
            let mut harm = 0.0;
            for v in self.foes(me) {
                let knocked_out = if tried.alive(v) { 0.0 } else { self.field.average };
                harm += f64::from(self.hp(v)) - f64::from(tried.hp(v)) + knocked_out;
            }
            if harm > most {
                (best, most) = (Some(aim), harm);
            }
        }
        best
    }
}

#[cfg(test)]
mod tests;
