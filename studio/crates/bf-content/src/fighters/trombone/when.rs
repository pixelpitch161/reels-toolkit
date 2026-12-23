//! When the second form's end happens, for its picture (`artist/finale.rs`) and its sound (`artist_sound.rs`) alike.

use bf_core::grid::Grid;

/// Seconds the loser flies to the middle of the picture.
pub(super) const FLIES: f64 = 0.8;
/// From one thing it paints on the loser to the next, and how long each takes.
const AGAIN: f64 = 2.6;
const TAKES: f64 = 0.7;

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
}

/// What it paints on the loser as long as there is time: the moustache, then more and more.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Touch {
    Moustache,
    Nose,
    Monocle,
    Brows,
    Goatee,
}

impl When {
    pub(super) fn new(grid: &Grid, t_ko: f64, t_hs: f64, t_solo: f64) -> When {
        When {
            t_ko,
            t_hs,
            t_solo,
            beat: grid.beat,
            away: grid.t_reassemble,
        }
    }

    /// Its beats: the four sides of the frame and the four sad notes. They end on the solo's first beat, or a beat or two
    /// later if the K.O. is too close to it.
    pub(super) fn bang(&self, i: usize) -> f64 {
        let first = self.t_solo - 3.0 * self.beat;
        let late = ((self.t_hs + 0.45 - first) / self.beat).ceil().max(0.0);
        first + (late + i.min(3) as f64) * self.beat
    }

    /// When it is sold (a K.O. near the video's end leaves less time).
    pub(super) fn sold(&self) -> f64 {
        let soon = (self.away - 1.0).max(self.bang(3) + 0.7);
        (self.t_ko + 3.75).max(self.bang(3) + 1.5).min(soon)
    }

    /// Everything it paints on the loser, with when: from and to.
    pub(super) fn touches(&self) -> impl Iterator<Item = (Touch, f64, f64)> + use<> {
        let a = self.sold() + 1.15;
        let z = a + 1.0;
        let end = self.away - 1.0;
        [
            Touch::Moustache,
            Touch::Nose,
            Touch::Monocle,
            Touch::Brows,
            Touch::Goatee,
        ]
        .into_iter()
        .enumerate()
        .map(move |(i, w)| {
            let t = z + AGAIN * i as f64;
            (w, if i == 0 { a } else { t - TAKES }, t)
        })
        .filter(move |q| q.2 < end)
    }

    /// When the small frame of an unsold work comes down: on the fourth note, or before it if there is hardly any time.
    pub(super) fn unsold(&self) -> f64 {
        self.bang(3).min((self.away - 1.7).max(self.bang(1)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whenever the K.O. comes: the four notes a beat apart, after the freeze; then the stamp; then the brush, one thing
    /// after the other; and nothing after everything is put away.
    #[test]
    fn the_end_is_in_order_whenever_the_ko_comes() {
        let grid = Grid::new(140.0);
        for i in 0..400 {
            let t_ko = 20.0 + 0.09 * f64::from(i);
            let t_hs = t_ko + 0.55;
            let t_solo = ((t_ko + 1.6) / grid.bar).ceil() * grid.bar;
            let w = When::new(&grid, t_ko, t_hs, t_solo);
            assert!(w.bang(0) >= t_hs + 0.45 - 1e-9 && w.bang(0) < t_hs + 0.45 + grid.bar);
            for j in 0..3 {
                assert!((w.bang(j + 1) - w.bang(j) - grid.beat).abs() < 1e-9);
            }
            assert!(w.sold() > w.bang(3));
            let all: Vec<_> = w.touches().collect();
            assert!(
                all.windows(2).all(|q| q[1].1 > q[0].2 + 0.9),
                "a look between two of them"
            );
            assert!(all.iter().all(|q| q.1 > w.sold() && q.2 < w.away));
            assert!(w.unsold() >= w.bang(1) - 1e-9 && w.unsold() <= w.bang(3));
        }
    }
}
