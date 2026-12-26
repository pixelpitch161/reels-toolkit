//! When the second form's end happens, for its picture (`party/finale.rs`) and its sound (`party_sound.rs`) alike.

use bf_core::grid::Grid;

/// Seconds after the K.O.'s freeze by which everybody has come together for the photograph.
const GATHER: f64 = 0.9;
/// Seconds the photograph wants before everything is put away.
const PHOTO: f64 = 1.3;

/// The clock of the end, whoever won.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct When {
    /// The K.O.'s freeze is over.
    pub(super) t_hs: f64,
    pub(super) beat: f64,
    /// Everything is put away.
    pub(super) away: f64,
    /// The Marimba won: when the mallet comes down on it, on a beat.
    pub(super) bonk: f64,
    /// There is so little time that the Dad does it without the ceremony.
    pub(super) quick: bool,
}

impl When {
    pub(super) fn new(grid: &Grid, t_hs: f64) -> When {
        let (beat, away) = (grid.beat, grid.t_reassemble);
        let on = |t: f64| (t / beat - 1e-9).ceil() * beat;
        let long = on(t_hs + GATHER + 4.0 * beat);
        let quick = long + PHOTO > away;
        When {
            t_hs,
            beat,
            away,
            bonk: if quick { on(t_hs + GATHER) } else { long },
            quick,
        }
    }

    /// It has struck its pose, the children round it.
    pub(super) fn posed(&self) -> f64 {
        self.t_hs + GATHER
    }

    /// The Dad lowers the camera, for the first time in the whole fight.
    pub(super) fn lowers(&self) -> f64 {
        self.bonk - if self.quick { 0.6 } else { 4.0 } * self.beat
    }

    /// Grandma holds out the mallet to him.
    pub(super) fn offers(&self) -> f64 {
        self.bonk - if self.quick { 0.5 } else { 3.0 } * self.beat
    }

    /// A child gets the camera, the other children take one step back, and for one beat nobody moves.
    pub(super) fn swaps(&self) -> f64 {
        self.bonk - if self.quick { 0.4 } else { 2.0 } * self.beat
    }

    /// The child's photograph, with its white border, stands still from here on.
    pub(super) fn photo(&self) -> f64 {
        self.bonk + self.beat
    }

    /// The Marimba lost: the sweets lie, the children dive on them, Grandma takes one, the bandana lands on the winner's
    /// eyes.
    pub(super) fn lands(&self) -> f64 {
        self.t_hs + 0.55
    }

    pub(super) fn dives(&self) -> f64 {
        self.t_hs + 0.8
    }

    pub(super) fn takes_one(&self) -> f64 {
        self.t_hs + 1.9
    }

    pub(super) fn blinds(&self) -> f64 {
        self.t_hs + 2.4
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whenever the K.O. comes: the pose first, then the camera, the mallet, the swap and the BONK on a beat, and the
    /// photograph before everything is put away.
    #[test]
    fn the_end_is_in_order_whenever_the_ko_comes() {
        let grid = Grid::new(140.0);
        for i in 0..400 {
            let w = When::new(&grid, 20.0 + 0.09 * f64::from(i));
            assert!(((w.bonk / w.beat).round() - w.bonk / w.beat).abs() < 1e-6, "on a beat");
            assert!(w.lowers() < w.offers() && w.offers() < w.swaps() && w.swaps() < w.bonk);
            assert!(w.lowers() >= w.posed() - 0.4 * w.beat * 2.0);
            if w.t_hs + 3.0 < w.away {
                assert!(w.photo() + 0.5 < w.away, "{} of {}", w.photo(), w.away);
            }
        }
    }
}
