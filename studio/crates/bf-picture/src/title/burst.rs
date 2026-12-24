//! When the remaster's card breaks: it cracks from the middle word, bursts like glass over the ring while the balls leap to
//! their corners, and at the end of the video its two halves slide together again. The arena draws it (`ring::remaster`).

use super::{OPEN_PX, TitleCard};
use bf_core::grid::Grid;

/// When what happens, in seconds of the video.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Burst {
    /// The cracks run out from the middle.
    pub crack: f64,
    /// The card bursts; its last pieces are gone.
    pub open: f64,
    pub gone: f64,
    /// The balls stand in the ring.
    pub land: f64,
    /// The halves slide together, and the card is whole.
    pub close: f64,
    pub shut: f64,
    pub dur: f64,
}

impl Burst {
    pub(crate) fn new(g: &Grid) -> Burst {
        let open = g.t_doors.0;
        // the balls stand in the ring before the count's 3; a fast tempo leaves them less time
        let k = ((g.bar - open - 0.02) / 0.35).clamp(0.3, 1.0);
        Burst {
            crack: open - 0.10,
            open,
            gone: open + 0.52,
            land: open + 0.35 * k,
            close: g.dur - 0.54,
            shut: g.dur - 0.10,
            dur: g.dur,
        }
    }

    /// Whether the card covers the whole frame.
    pub(crate) fn covers(&self, t: f64) -> bool {
        t < self.open || t >= self.shut
    }

    /// Whether the balls of the card are the fighters, and not the ring's own.
    pub(crate) fn hides_fighters(&self, t: f64) -> bool {
        t < self.land
    }

    /// How far the card is open, as the classic card's doors say it.
    pub(super) fn door_offset(&self, t: f64) -> f64 {
        if self.covers(t) {
            0.0
        } else if t < self.gone {
            OPEN_PX * (t - self.open) / (self.gone - self.open)
        } else if t >= self.close {
            OPEN_PX * (1.0 - (t - self.close) / (self.shut - self.close))
        } else {
            OPEN_PX
        }
    }
}

impl TitleCard {
    /// This card as the remaster's. It is drawn by the arena and not by [`TitleCard::draw`].
    #[must_use]
    pub(crate) fn into_burst(mut self) -> TitleCard {
        self.bold = None;
        self.burst = Some(Burst::new(&self.grid));
        self
    }

    /// When the remaster's card breaks and comes back.
    pub(crate) fn burst(&self) -> Option<&Burst> {
        self.burst.as_ref()
    }

    /// Whether the card, drawn by its own arena, covers the whole frame at `t`.
    pub(crate) fn covers(&self, t: f64) -> bool {
        self.walk.is_some_and(|w| w.covers(t)) || self.burst.is_some_and(|b| b.covers(t))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_every_tempo_the_balls_stand_before_the_count_and_the_card_is_whole_at_both_ends() {
        for bpm in 60..=200 {
            let g = Grid::new(f64::from(bpm));
            let b = Burst::new(&g);
            assert!(b.crack > 0.0 && b.crack < b.open, "{bpm}");
            assert!(b.open < b.land && b.land < g.bar && b.gone < g.t_fight, "{bpm} {b:?}");
            assert!(g.t_fight < b.close && b.close < b.shut && b.shut < b.dur, "{bpm}");
            assert!(b.covers(0.0) && b.covers(b.dur - 1e-9) && !b.covers(b.land), "{bpm}");
            assert_eq!((b.door_offset(0.0), b.door_offset(b.shut)), (0.0, 0.0));
            assert_eq!((b.door_offset(b.gone), b.door_offset(b.close)), (OPEN_PX, OPEN_PX));
        }
    }
}
