//! What a fight remembers of its turns: everybody's last walk, and every hit there was. For the moves that bring it back.
//!
//! Only the fight that is really played writes it down; a brain looks at the same pages.

use std::cmp::Reverse;
use std::rc::Rc;

use crate::state::{Fight, HEADS, Row};

/// A walk: what a fighter did on foot in its last turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Road {
    /// The square it set off from.
    pub from: u8,
    /// The squares it walked over, one after the other, with the last one (none: it stood still, or missed its turn).
    pub over: Row,
}

/// A hit that took health.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Hurt {
    /// Who was behind it.
    pub by: u8,
    /// Whom it hit.
    pub who: u8,
    /// Where that one stood.
    pub at: u8,
    /// The health it took.
    pub d: u16,
}

/// All of it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Memory {
    roads: [Option<Road>; HEADS],
    hits: Vec<Hurt>,
}

impl Memory {
    /// The last walk of `v`, once it has had a turn.
    pub fn road(&self, v: usize) -> Option<Road> {
        self.roads[v]
    }

    /// The `n` hardest hits so far, the hardest first; of two as hard the later one.
    pub fn hardest(&self, n: usize) -> Vec<Hurt> {
        let mut hits: Vec<Hurt> = self.hits.iter().rev().copied().collect();
        hits.sort_by_key(|h| Reverse(h.d));
        hits.truncate(n);
        hits
    }
}

impl Fight {
    /// The turn of `v` is over: this was its walk.
    pub fn remember_walk(&mut self, v: usize) {
        if self.is_real() {
            let (from, over) = (self.now.start, self.now.path);
            Rc::make_mut(&mut self.memory).roads[v] = Some(Road { from, over });
        }
    }

    /// `by` has just taken `d` health off `v`.
    pub fn remember_hit(&mut self, v: usize, by: usize, d: u16) {
        if self.is_real() {
            let hit = Hurt {
                by: by as u8,
                who: v as u8,
                at: self.of(v).at,
                d,
            };
            Rc::make_mut(&mut self.memory).hits.push(hit);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::fighters::testing::{on_stage, q, turn, walks};

    #[test]
    fn a_fight_remembers_walks_and_hits() {
        let mut fight = on_stage(&[("BASS RECORDER", (0, 0)), ("TUBA", (4, 4))]);
        assert_eq!(fight.memory.road(1), None);
        walks(&mut fight, 1, &[(3, 4), (2, 4)]);
        let road = fight.memory.road(1).unwrap();
        assert_eq!(usize::from(road.from), q(&fight, 4, 4));
        assert_eq!(
            road.over.into_iter().collect::<Vec<_>>(),
            [q(&fight, 3, 4), q(&fight, 2, 4)]
        );
        // The turn after that it stands still.
        turn(&mut fight, 1, &[], None);
        let road = fight.memory.road(1).unwrap();
        assert_eq!((usize::from(road.from), road.over.len()), (q(&fight, 2, 4), 0));
        // The hardest hit comes first, whoever made it.
        fight.hit_for(0, 1, 30.0);
        fight.hit_for(1, 0, 90.0);
        fight.hit_for(0, 1, 60.0);
        let hits = fight.memory.hardest(2);
        assert_eq!(
            hits.iter().map(|h| (h.by, h.who, h.d)).collect::<Vec<_>>(),
            [(1, 0, 90), (0, 1, 60)]
        );
        assert_eq!(usize::from(hits[1].at), q(&fight, 2, 4));
        // In a head nothing is written down.
        let mut head = fight.imagined();
        head.hit_for(0, 1, 200.0);
        assert_eq!(head.memory.hardest(1)[0].d, 90);
    }
}
