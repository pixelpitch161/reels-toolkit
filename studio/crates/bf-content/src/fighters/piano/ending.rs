//! When what happens after the K.O. in a fight of the PIANO's second form: the picture (`form2/finale.rs`) draws it and the
//! part (`sound/`) plays it, both from here. In each of its four endings somebody goes down its row, G F E D C, then B, and
//! then the A is played, two beats after the big words are gone. So everything counts backwards from the A.

use bf_core::event::Event;
use bf_core::show::Show;

use super::keys as key;

/// Whether the recording has a second form's PIANO on side `k`.
pub(super) fn second_form(events: &[Event], k: usize) -> bool {
    events.iter().any(|e| e.kind == "pn_pose" && e.who() == Some(k))
}

/// Beats from the moment everything comes back together (the big words are gone) to the A.
pub(super) const AFTER_WORDS: f64 = 2.0;
/// Seconds from the end of the K.O.'s freeze to the first note at the earliest.
const READY: f64 = 1.0;

/// How a fight ended for it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Kind {
    /// It won, and has never played the A: the cat plays it.
    #[default]
    Cat,
    /// It won, and has played the A: the red key comes down again, on its own lid.
    Falls,
    /// It lost, and never dared: now it does.
    Dares,
    /// It lost, and has played the A: the red key comes down on the winner's head.
    Hits,
}

/// The ending of a fight.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Ending {
    pub(super) kind: Kind,
    /// The K.O.'s freeze is over; the A; a beat.
    pub(super) hs: f64,
    pub(super) a: f64,
    pub(super) beat: f64,
}

/// Beats before the A, and the key: what is played on the way there.
type Way = &'static [(f64, i64)];

/// The cat's paws, a beat each; then it washes itself, and gets up for the B.
const CAT: Way = &[
    (-13.0, key::G),
    (-12.0, key::F),
    (-11.0, key::E),
    (-10.0, key::D),
    (-9.0, key::C),
    (-2.0, key::B),
];
/// Its own beaten ball rolls down the row, slower and slower.
const ROLLS: Way = &[
    (-11.0, key::G),
    (-9.5, key::F),
    (-8.0, key::E),
    (-6.5, key::D),
    (-5.0, key::C),
    (-2.0, key::B),
];
/// It plays its eight notes once more, a beat each; with less time, an eighth each.
const PLAYS: Way = &[
    (-11.0, key::E),
    (-10.0, key::DS),
    (-9.0, key::E),
    (-8.0, key::DS),
    (-7.0, key::E),
    (-6.0, key::B),
    (-5.0, key::D),
    (-4.0, key::C),
];
const PLAYS_FAST: Way = &[
    (-7.5, key::E),
    (-7.0, key::DS),
    (-6.5, key::E),
    (-6.0, key::DS),
    (-5.5, key::E),
    (-5.0, key::B),
    (-4.5, key::D),
    (-4.0, key::C),
];
/// Its foot on the stump: a puff of smoke and no note.
pub(super) const PUFF: f64 = -3.0;
/// The last stick on the winner's head goes off.
pub(super) const POP: f64 = 2.0;

impl Ending {
    pub(super) fn of(show: &Show, events: &[Event], k: usize) -> Ending {
        let played = events.iter().any(|e| e.kind == "pn_a" && e.who() == Some(k));
        let beat = show.grid.beat;
        Ending {
            kind: match (k == show.win, played) {
                (true, false) => Kind::Cat,
                (true, true) => Kind::Falls,
                (false, false) => Kind::Dares,
                (false, true) => Kind::Hits,
            },
            hs: show.t_hs,
            a: show.grid.t_reassemble + AFTER_WORDS * beat,
            beat,
        }
    }

    /// Beats from the A (before it: less than 0).
    pub(super) fn b(&self, t: f64) -> f64 {
        (t - self.a) / self.beat
    }

    /// When beat `b` of it is.
    pub(super) fn at(&self, b: f64) -> f64 {
        self.a + b * self.beat
    }

    /// The first beat there is time for.
    pub(super) fn first(&self) -> f64 {
        self.b(self.hs + READY)
    }

    /// What is played before the A: beats from it, the key. Late in the video the first of them are left out.
    pub(super) fn way(&self) -> Vec<(f64, i64)> {
        let first = self.first();
        let way = match self.kind {
            Kind::Cat => CAT,
            Kind::Falls if first <= PLAYS[0].0 => PLAYS,
            Kind::Falls => PLAYS_FAST,
            Kind::Dares | Kind::Hits => ROLLS,
        };
        way.iter().copied().filter(|n| n.0 >= first).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_late_knockout_leaves_out_the_first_notes() {
        let mut e = Ending {
            kind: Kind::Cat,
            hs: 40.0,
            a: 58.0,
            beat: 0.43,
        };
        assert_eq!(e.way().len(), 6);
        e.hs = 53.0;
        let way = e.way();
        assert!(way.len() < 6 && way.last() == Some(&(-2.0, key::B)));
        for w in [CAT, ROLLS, PLAYS, PLAYS_FAST] {
            assert!(w.windows(2).all(|p| p[0].0 < p[1].0) && w.iter().all(|n| n.1 != key::A));
        }
    }
}
