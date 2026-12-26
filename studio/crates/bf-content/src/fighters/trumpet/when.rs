//! When the second form's end happens, for its picture (`herald/finale.rs`) and its sound (`herald_sound.rs`) alike.

use bf_core::grid::Grid;

/// Seconds the carpet takes to come rolling toward the viewer.
pub(super) const UNROLLS: f64 = 1.0;
/// How many little steps the king takes to the loser, how many on his way out, and how many he takes a beat.
pub(super) const TO: usize = 8;
pub(super) const OUT: usize = 14;
/// Seconds the crown takes from the loser's head to his, and his feet take to find their way under it.
pub(super) const TAKES: f64 = 0.9;
pub(super) const LOST: f64 = 0.8;
/// Seconds it falls from the edge of the ring.
pub(super) const DROPS: f64 = 0.32;

/// The VS card: its carpet rolls over the line between the two, and bumps into the enemy's side: from when to when, in seconds
/// after beat 2 (both names are up by then).
pub(super) const ROLLS_OVER: (f64, f64) = (0.1, 0.36);

/// The clock of the end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct When {
    pub(super) t_ko: f64,
    /// The K.O.'s freeze is over; the winner's solo begins.
    pub(super) t_hs: f64,
    pub(super) t_solo: f64,
    pub(super) beat: f64,
    /// Everything is put away.
    pub(super) away: f64,
    /// How much faster than it likes it all has to go (1: there is time).
    pub(super) hurry: f64,
}

impl When {
    pub(super) fn new(grid: &Grid, t_ko: f64, t_hs: f64, t_solo: f64) -> When {
        let mut w = When {
            t_ko,
            t_hs,
            t_solo,
            beat: grid.beat,
            away: grid.t_reassemble,
            hurry: 1.0,
        };
        let needs = w.gone() - t_hs;
        let has = w.away - 0.5 - t_hs;
        if needs > has {
            w.hurry = needs / has.max(0.8);
        }
        w
    }

    /// `secs` of the end's own time after the freeze.
    fn at(&self, secs: f64) -> f64 {
        self.t_hs + secs / self.hurry
    }

    /// The Trumpet has won: the carpet begins to roll, and lies.
    pub(super) fn rolls(&self) -> f64 {
        self.at(0.3)
    }

    pub(super) fn lies(&self) -> f64 {
        self.at(0.3 + UNROLLS)
    }

    /// The king's step `i` (from 0), on his way to the loser.
    pub(super) fn step(&self, i: usize) -> f64 {
        self.at(0.3 + UNROLLS + 0.5 * self.beat * (i as f64 + 1.0))
    }

    /// He is there; he has the crown on, and is lost in it.
    pub(super) fn there(&self) -> f64 {
        self.step(TO - 1)
    }

    pub(super) fn crowned(&self) -> f64 {
        self.there() + (0.25 + TAKES) / self.hurry
    }

    /// The crown's step `i` (from 0), on its way out of the picture; the last one is out of it.
    pub(super) fn leaves(&self, i: usize) -> f64 {
        self.crowned() + (LOST + 0.5 * self.beat * (i as f64 + 1.0)) / self.hurry
    }

    /// Nobody is left on the carpet.
    pub(super) fn gone(&self) -> f64 {
        self.leaves(OUT - 1)
    }

    /// It has walked over the edge of the ring, and lies on the floor beside it.
    pub(super) fn lands(&self) -> f64 {
        self.gone() + DROPS
    }

    /// The Trumpet has lost: its last carpet rolls to the winner, and lies.
    pub(super) fn last(&self) -> (f64, f64) {
        (self.at(0.25), self.at(0.95))
    }

    /// The last three notes: two cracked ones of its own, and the winner's.
    pub(super) fn note(&self, i: usize) -> f64 {
        self.at(1.1 + self.beat * i.min(2) as f64)
    }

    /// The crown comes down on the winner from here on, until the winner's note.
    pub(super) fn falls(&self) -> f64 {
        self.note(1)
    }

    /// The feather has reached the floor.
    pub(super) fn feather(&self) -> f64 {
        self.note(2) + 2.4 / self.hurry
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whenever the K.O. comes, everything of the end comes in its order, and is over before everything is put away.
    #[test]
    fn the_end_is_in_order_whenever_the_ko_comes() {
        let grid = Grid::new(140.0);
        for i in 0..400 {
            let t_ko = 20.0 + 0.09 * f64::from(i);
            let t_hs = t_ko + 0.55;
            let t_solo = ((t_ko + 1.6) / grid.bar).ceil() * grid.bar;
            let w = When::new(&grid, t_ko, t_hs, t_solo);
            let all = [
                w.t_hs,
                w.rolls(),
                w.lies(),
                w.step(0),
                w.there(),
                w.crowned(),
                w.leaves(0),
                w.gone(),
            ];
            assert!(all.windows(2).all(|q| q[1] > q[0]), "{all:?}");
            let lost = [
                w.t_hs,
                w.last().0,
                w.last().1,
                w.note(0),
                w.note(1),
                w.note(2),
                w.feather(),
            ];
            assert!(lost.windows(2).all(|q| q[1] > q[0]), "{lost:?}");
            if t_ko < w.away - 3.0 {
                assert!(w.gone() < w.away && w.feather() < w.away, "{} of {}", w.gone(), w.away);
            }
        }
    }
}
