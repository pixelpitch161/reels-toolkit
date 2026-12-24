//! When the things of the second form happen, for its picture (`form2.rs`) and its sound (`form2_sound.rs`) alike.
//! The beats of its moves are written in the engine too (`bf_sim::brain::accordion`): change them together.

use bf_core::grid::Grid;

/// The tune, in beats from the clap: it pulls, pushes, pulls again; one end slips; he is at the rope. (The picture
/// and the sound go by the engine's events there.)
#[cfg(test)]
pub(super) mod play {
    pub const PULLS: [f64; 3] = [0.5, 1.5, 2.25];
    pub const SNAP: f64 = 3.5;
    pub const ROPE: f64 = 4.0;
}

/// PAPER DOLLS, in beats.
pub(super) mod dolls {
    pub const CLAP: f64 = 1.0;
    pub const PULL: f64 = 2.0;
    pub const KICKS: [f64; 4] = [2.5, 3.0, 4.0, 5.0];
    pub const HOPS: [f64; 4] = [3.5, 4.5, 5.5, 6.0];
    pub const PACKS: [f64; 2] = [5.0, 5.5];
    pub const STILL: f64 = 6.25;
    pub const SHUT: f64 = 7.0;
    #[cfg(test)]
    pub const THROW: f64 = 7.35;
}

/// DOWNSTAIRS, in beats, and where the stairs are (ring units, along one side of the ring: see the engine's file).
pub(super) mod stairs {
    pub const TOP: f64 = 1.0;
    #[cfg(test)]
    pub const FLOPS: [f64; 3] = [2.0, 3.0, 4.0];
    pub const UP: f64 = 4.5;
    pub const FLAT: f64 = 7.0;
    pub const THROUGH: f64 = 7.5;
    pub const POST: f64 = 7.75;
    pub const STEPS: usize = 4;
    pub const DEEP: f64 = 1.0;
    pub const RISE: f64 = 0.9;
    pub const HEAD: f64 = -2.7;
    pub const FOOT: f64 = 1.3;
    pub const LINE: f64 = -0.1;
    pub const WIDE: f64 = 2.3;
}

/// THE BIG SQUEEZE, in beats.
pub(super) mod big {
    pub const FLAT: f64 = 1.0;
    pub const HANDS: f64 = 3.0;
    pub const SQUEEZES: [f64; 2] = [4.0, 6.0];
    pub const OPENS: [f64; 2] = [5.0, 7.0];
    pub const SHUT: f64 = 8.0;
    pub const ROCKS: [f64; 2] = [9.0, 9.5];
    pub const CLICK: f64 = 10.25;
    pub const BURST: f64 = 11.0;
}

/// The VS card, in beats from the video's first frame: its arms reach over and shut on the enemy's half; that springs
/// back.
pub(super) mod card {
    pub const REACH: f64 = 1.85;
    pub const SHUT: f64 = 2.35;
    pub const SPRING: f64 = 2.5;
}

/// The clock of the end, whoever wins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct End {
    /// The K.O.'s freeze is over.
    pub(super) t_hs: f64,
    beat: f64,
    /// Everything is put away.
    pub(super) away: f64,
    /// So little time that it goes straight to us.
    quick: bool,
}

/// What it does with the video in one bar of its solo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Bar {
    /// It hugs it: in for two beats, out for two; to this share of its width.
    Hug(f64),
    /// One crease has stayed: it strokes it flat.
    Stroke,
    /// It rocks it in its arms, from side to side, on the beat.
    Rock,
    /// It pats it on the back, twice ([`us::PATS`]).
    Pat,
    /// It claps it shut and pulls it out as a row of paper dolls ([`us`]).
    Dolls,
}

/// What it does with us, in beats from the bar.
pub(super) mod us {
    pub const PATS: [f64; 2] = [1.0, 2.0];
    /// The video is shut, and is pulled out again as three of itself; those kick; shut; it is the one it was.
    pub const SHUT: f64 = 1.0;
    pub const KICKS: [f64; 3] = [2.0, 2.5, 3.0];
    pub const BACK: f64 = 3.6;
    /// When it has lost and squeezes the winner: in beats from there he slips up out of its arms, for a beat and a
    /// half.
    pub const SLIPS: f64 = 1.5;
}

impl End {
    pub(super) fn new(grid: &Grid, t_hs: f64) -> End {
        End {
            t_hs,
            beat: grid.beat,
            away: grid.t_reassemble,
            quick: grid.t_reassemble - t_hs < 9.0,
        }
    }

    fn beat_from(&self, t: f64) -> f64 {
        (t / self.beat - 1e-6).ceil() * self.beat
    }

    // ------------------------------------------------------------------------------------------------ it has won

    /// Its open arms close where the enemy was: nobody.
    pub(super) fn hugs_air(&self) -> f64 {
        self.t_hs + 0.25
    }

    /// It looks left, it looks right.
    pub(super) fn looks(&self) -> Option<[f64; 2]> {
        (!self.quick).then_some([self.t_hs + 1.0, self.t_hs + 1.65])
    }

    /// It sees us: its arms fly open.
    pub(super) fn sees(&self) -> f64 {
        self.t_hs + if self.quick { 0.8 } else { 2.35 }
    }

    /// It comes up to the glass, from and to.
    pub(super) fn comes(&self) -> (f64, f64) {
        (self.sees() + 0.35, self.grips() - 0.05)
    }

    /// Its two boards are on the two edges of the video: on a beat.
    pub(super) fn grips(&self) -> f64 {
        self.beat_from(self.sees() + 1.05)
    }

    /// It lets go of us and goes back.
    pub(super) fn leaves(&self) -> f64 {
        self.away - 1.25
    }

    /// What it does with the video, a bar each, from its first beat: gentle, a little less gentle, the crease that
    /// stayed; then it rocks us, makes a row of paper dolls of us, and pats us on the back.
    pub(super) fn bars(&self) -> impl Iterator<Item = (f64, Bar)> + use<> {
        let bar = 4.0 * self.beat;
        let first = (((self.grips() + 0.9 * self.beat) / bar) - 1e-6).ceil() * bar;
        let (first, last) = if self.quick {
            (self.grips() + self.beat, self.leaves())
        } else {
            (first, self.leaves())
        };
        let does = [
            Bar::Hug(0.86),
            Bar::Hug(0.78),
            Bar::Stroke,
            Bar::Rock,
            Bar::Dolls,
            Bar::Hug(0.72),
            Bar::Pat,
            Bar::Rock,
            Bar::Hug(0.78),
            Bar::Stroke,
            Bar::Hug(0.72),
            Bar::Dolls,
        ];
        (0..24)
            .map(move |i| (first + bar * f64::from(i), does[i as usize % does.len()]))
            .take_while(move |q| q.0 + bar < last + 0.05)
    }

    // ------------------------------------------------------------------------------------------------ it has lost

    /// Its two boards hit the floor, its bellows wide open between them.
    pub(super) fn drops(&self) -> [f64; 2] {
        [self.t_hs + 0.38, self.t_hs + 0.56]
    }

    /// One long groan, from and to.
    pub(super) fn groans(&self) -> (f64, f64) {
        (self.t_hs + 0.6, self.t_hs + 2.6)
    }

    /// Whether the K.O. came so late that it goes straight for the winner, without the pats.
    fn late(&self) -> bool {
        self.away - self.t_hs < 10.2
    }

    /// One limp board pats the winner, twice, on two beats (not if there is no time).
    pub(super) fn pats(&self) -> Option<[f64; 2]> {
        let a = self.beat_from(self.t_hs + 3.3);
        (!self.late()).then_some([a, a + self.beat])
    }

    /// It still wants to be held: its arms creep round the winner, from and to, and stay there. With its second breath,
    /// or with the first one if there is no time for three; after a late K.O. while it groans.
    pub(super) fn holds(&self) -> Option<(f64, f64)> {
        let creeps = |t: f64| (t - 0.9, t + 0.3);
        if self.late() {
            return (self.away - self.t_hs > 4.6).then(|| creeps(self.t_hs + 2.4));
        }
        let breaths: Vec<f64> = self.breaths().map(|b| b.0).collect();
        match breaths[..] {
            [_, a, _, ..] | [a, ..] => Some(creeps(a)),
            [] => None,
        }
    }

    /// It holds the winner, and gives him a squeeze between two breaths: from when on.
    pub(super) fn cuddles(&self) -> impl Iterator<Item = f64> + use<> {
        let (beat, last) = (self.beat, self.away - 1.2);
        let first = match self.holds() {
            Some(_) if self.late() => self.squeezes_soon(),
            Some((_, b)) => b - 0.3 + 4.0 * beat,
            None => last,
        };
        (0..6)
            .map(move |i| first + 8.0 * beat * f64::from(i))
            .take_while(move |t| t + 3.0 * beat < last)
    }

    /// The first squeeze after a late K.O.
    fn squeezes_soon(&self) -> f64 {
        self.beat_from(self.t_hs + 2.8)
    }

    /// It breathes once more, ever smaller: when, and how much of a breath.
    pub(super) fn breaths(&self) -> impl Iterator<Item = (f64, f64)> + use<> {
        let from = match self.pats() {
            Some(p) => p[1] + 2.0,
            None => self.squeezes_soon() + 4.0 * self.beat,
        };
        let (gap, last) = (8.0 * self.beat, self.away - 1.4);
        (0..6)
            .map(move |i| (from + gap * f64::from(i), 0.62 - 0.12 * f64::from(i)))
            .take_while(move |q| q.0 + 1.2 < last && q.1 > 0.05)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whenever the K.O. comes, the end is in order and over in time.
    #[test]
    fn the_end_is_in_order_whenever_the_ko_comes() {
        let grid = Grid::new(140.0);
        for i in 0..350 {
            let e = End::new(&grid, 20.0 + 0.09 * f64::from(i));
            assert!(e.hugs_air() < e.sees() && e.sees() < e.comes().0 && e.comes().1 < e.grips());
            if let Some(l) = e.looks() {
                assert!(e.hugs_air() < l[0] && l[1] < e.sees());
            }
            let bars: Vec<_> = e.bars().collect();
            if e.away - e.t_hs > 9.0 {
                assert!(bars.len() >= 2 && bars[0].0 > e.grips());
            }
            for w in bars.windows(2) {
                assert!((w[1].0 - w[0].0 - 4.0 * grid.beat).abs() < 1e-9);
            }
            assert!(bars.iter().all(|b| b.0 + 4.0 * grid.beat < e.leaves() + 0.06));
            assert!(e.groans().1 < e.t_hs + 3.0);
            if let Some(p) = e.pats() {
                assert!(p[0] > e.groans().1 && p[1] < e.away - 1.0);
            }
            assert!(e.breaths().all(|b| b.0 < e.away - 1.0));
            // it gets to hold the winner, and to squeeze him, unless there is no time at all
            let holds = e.holds();
            assert_eq!(holds.is_some(), e.away - e.t_hs > 4.6);
            assert!(e.cuddles().count() >= usize::from(e.away - e.t_hs > 6.2));
            for t in e.cuddles() {
                assert!(holds.is_some_and(|h| h.1 < t + 0.1) && t < e.away - 2.0);
                assert!(e.breaths().all(|b| (b.0 - t).abs() > 1.5));
            }
        }
    }
}
