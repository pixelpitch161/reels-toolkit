//! What stands before the signs. The signs hang at the back of the hall, over the entrances, so a ball that flies high, a
//! giant apple or a board that drops from the roof is nearer than they are and covers them. The signs are drawn on the
//! finished picture, though, where no dimming reaches them; so the frame notes here which of their pixels the fighters
//! and their effects have painted over, and these are laid back over the signs.
//!
//! Only what is really there counts: a pixel that has grown darker with all the others (a special dims the hall) or a
//! little brighter (a light passes) is still the sign's. Where a light or a thin thing is taken for a cover, the sign in the
//! hall itself shows through it, which says the same.

use super::px::{Px, WI, put};
use super::signs::FACE;
use crate::img::Rgb8;

/// The rows it keeps an eye on: the signs with their frames, what stands on these, and their lean.
const ROWS: (i32, i32) = (FACE.0 - 48, FACE.1 + 26);
const HIGH: usize = (ROWS.1 - ROWS.0) as usize;
const WIDE: usize = WI as usize;
/// How far from what the hall's light makes of it a pixel must be to be painted over.
const MOVED: f64 = 30.0;
/// The light is not the same everywhere: a pixel may have this much less or more of it, if its colour keeps within so much.
const UNEVEN: (f64, f64) = (0.55, 1.8);
const HUE: f64 = 16.0;
/// A channel is dark up to here; the brightest quarter of the pixels are the lit ones, if they are as bright as this.
const DARK: f64 = 30.0;
/// So little is no change, and so little colour is grey.
const SAME: f64 = 8.0;
const GREY: f64 = 14.0;
/// A hole is closed when so many of its eight neighbours are covered, when there is a cover so near on all four sides, or
/// when it is a slit with one very near on two opposite sides.
const HOLE: usize = 5;
const NEAR: i32 = 14;
const SLIT: i32 = 6;

/// The pixels before the signs on one frame.
pub(in crate::ring) struct Front {
    was: Vec<[f64; 3]>,
    over: Vec<bool>,
}

impl Front {
    pub(in crate::ring) fn new() -> Front {
        Front {
            was: vec![[0.0; 3]; WIDE * HIGH],
            over: vec![false; WIDE * HIGH],
        }
    }

    fn spots() -> impl Iterator<Item = (usize, usize)> {
        (0..WIDE * HIGH).map(|i| (i, ROWS.0 as usize * WIDE + i))
    }

    /// Takes down the picture before something is painted; `at`: its pixel by its number.
    pub(in crate::ring) fn before(&mut self, at: impl Fn(usize) -> [f64; 3]) {
        for (i, p) in Front::spots() {
            self.was[i] = at(p);
        }
    }

    /// What has been painted since is behind the signs, but for what is within `reach` pixels of `mid`.
    pub(in crate::ring) fn behind(&mut self, mid: (f64, f64), reach: f64, at: impl Fn(usize) -> [f64; 3]) {
        for (i, p) in Front::spots() {
            let (dx, dy) = ((p % WIDE) as f64 + 0.5 - mid.0, (p / WIDE) as f64 + 0.5 - mid.1);
            if dx * dx + dy * dy >= reach * reach {
                self.was[i] = at(p);
            }
        }
    }

    /// Notes what has been painted since.
    pub(in crate::ring) fn after(&mut self, at: impl Fn(usize) -> [f64; 3]) {
        let now: Vec<[f64; 3]> = Front::spots().map(|(_, p)| at(p)).collect();
        let change = Change::between(&self.was, &now);
        if change.grey {
            return;
        }
        for ((over, was), now) in self.over.iter_mut().zip(&self.was).zip(&now) {
            *over |= change.covered(*was, *now);
        }
    }

    /// The noted pixels as `img` shows them now, for [`lay`] once the signs are drawn. Holes (a dark line or a dark part of
    /// a drawing) are closed.
    pub(in crate::ring) fn take(&self, img: &Rgb8) -> Vec<(i32, i32, Px)> {
        if !self.over.contains(&true) {
            return Vec::new();
        }
        // (a lone pixel is a spark's or a light's, not a thing's)
        let lone = grown(&self.over, |on, n| on && n > 1);
        // (twice: what the first round leaves of a wide hole is small enough for the second)
        let full = grown(&enclosed(&enclosed(&lone)), |on, n| on || n >= HOLE);
        (Front::spots().zip(full))
            .filter(|(_, on)| *on)
            .map(|((_, p), _)| {
                let (x, y) = (p % WIDE, p / WIDE);
                let c = img.px(x, y);
                (x as i32, y as i32, [c[0], c[1], c[2]])
            })
            .collect()
    }
}

/// Each pixel anew from itself and how many of its eight neighbours are on.
fn grown(on: &[bool], rule: impl Fn(bool, usize) -> bool) -> Vec<bool> {
    let (w, h) = (WIDE as i32, HIGH as i32);
    let is = |x: i32, y: i32| (0..w).contains(&x) && (0..h).contains(&y) && on[(y * w + x) as usize];
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| {
            let round = (-1..2).flat_map(|j| (-1..2).map(move |i| (i, j)));
            rule(
                is(x, y),
                round.filter(|&(i, j)| (i, j) != (0, 0) && is(x + i, y + j)).count(),
            )
        })
        .collect()
}

/// `on` with every pixel that has one of them within [`NEAR`] on all four sides, or within [`SLIT`] on two opposite ones.
fn enclosed(on: &[bool]) -> Vec<bool> {
    // how far away the last one was, going there and back along the rows and up and down the columns
    let run = |line: &mut dyn Iterator<Item = usize>, far: &mut [i32]| {
        let mut ago = NEAR;
        for i in line {
            ago = if on[i] { 0 } else { ago + 1 };
            far[i] = ago;
        }
    };
    let mut far = [0; 4].map(|_| vec![0; on.len()]);
    for y in 0..HIGH {
        run(&mut (0..WIDE).map(|x| y * WIDE + x), &mut far[0]);
        run(&mut (0..WIDE).rev().map(|x| y * WIDE + x), &mut far[1]);
    }
    for x in 0..WIDE {
        run(&mut (0..HIGH).map(|y| y * WIDE + x), &mut far[2]);
        run(&mut (0..HIGH).rev().map(|y| y * WIDE + x), &mut far[3]);
    }
    (0..on.len())
        .map(|i| {
            let [w, e, n, s] = [0, 1, 2, 3].map(|side| far[side][i]);
            (w + e).min(n + s) <= SLIT + 1 || w.max(e).max(n).max(s) <= NEAR
        })
        .collect()
}

/// Lays `kept` over the signs.
pub(in crate::ring) fn lay(img: &mut Rgb8, kept: &[(i32, i32, Px)]) {
    for &(x, y, c) in kept {
        put(img, x, y, c);
    }
}

/// What has happened to the light of the whole hall: how much of each channel is left, and what was added to it (a night
/// that falls is blue).
#[derive(Clone, Copy, Debug)]
struct Change {
    left: [f64; 3],
    added: [f64; 3],
    /// All the colour has gone (an old film): nothing has been painted, and the signs keep theirs.
    grey: bool,
}

impl Change {
    /// Read off most of the pixels: what became of the dark ones, and of the lit ones. A thing that covers half of the lit
    /// ones leaves the light as it was.
    fn between(was: &[[f64; 3]], now: &[[f64; 3]]) -> Change {
        let nth = |mut v: Vec<f64>, part: f64| {
            let i = ((v.len() as f64 * part) as usize).min(v.len().max(1) - 1);
            (!v.is_empty()).then(|| *v.select_nth_unstable_by(i, f64::total_cmp).1)
        };
        let pairs = |c: usize| was.iter().zip(now).map(move |(w, n)| (w[c], n[c]));
        let lit = [0, 1, 2].map(|c| nth(was.iter().map(|w| w[c]).collect(), 0.75).unwrap_or(0.0).max(DARK));
        let none = Change {
            left: [1.0; 3],
            added: [0.0; 3],
            grey: false,
        };
        let bright = || was.iter().zip(now).filter(|(w, _)| (0..3).any(|c| w[c] >= lit[c]));
        let same = bright()
            .filter(|(w, n)| (0..3).all(|c| (w[c] - n[c]).abs() <= SAME))
            .count();
        if same * 5 >= bright().count() * 2 {
            return none;
        }
        let colour = |p: &[f64; 3]| p[0].max(p[1]).max(p[2]) - p[0].min(p[1]).min(p[2]) > GREY;
        let coloured = |v: &[[f64; 3]]| v.iter().filter(|p| colour(p)).count();
        if coloured(now) * 20 < now.len() && coloured(was) * 5 > was.len() {
            return Change { grey: true, ..none };
        }
        let added =
            [0, 1, 2].map(|c| nth(pairs(c).filter(|p| p.0 <= DARK).map(|(w, n)| n - w).collect(), 0.5).unwrap_or(0.0));
        let left = [0, 1, 2].map(|c| {
            nth(
                pairs(c)
                    .filter(|p| p.0 >= lit[c])
                    .map(|(w, n)| (n - added[c]) / w)
                    .collect(),
                0.5,
            )
            .unwrap_or(1.0)
            .clamp(0.0, 2.0)
        });
        Change {
            left,
            added,
            grey: false,
        }
    }

    /// Whether a pixel that was `was` and is `now` has been painted over, beside that change.
    fn covered(self, was: [f64; 3], now: [f64; 3]) -> bool {
        let own = [0, 1, 2].map(|c| self.left[c] * was[c]);
        let now = [0, 1, 2].map(|c| now[c] - self.added[c]);
        if (0..3).all(|c| (now[c] - own[c]).abs() <= MOVED) {
            return false;
        }
        let sum = |c: [f64; 3]| c[0] + c[1] + c[2];
        let more = sum(now) / sum(own).max(1.0);
        !(UNEVEN.0..UNEVEN.1).contains(&more) || (0..3).any(|c| (now[c] - own[c] * more).abs() > HUE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thing_covers_a_dimming_does_not() {
        let (face, letter) = ([8.0, 6.0, 20.0], [240.0, 200.0, 160.0]);
        let was: Vec<[f64; 3]> = (0..100).map(|i| if i % 4 == 0 { letter } else { face }).collect();
        // a blue night falls: less light, and a little blue on everything
        let night = |c: [f64; 3]| [c[0] * 0.3 + 4.0, c[1] * 0.3 + 4.0, c[2] * 0.4 + 24.0];
        let mut now: Vec<[f64; 3]> = was.iter().map(|c| night(*c)).collect();
        // an apple before a fifth of it, and something black before one letter
        (0..20).for_each(|i| now[i] = [200.0, 30.0, 40.0]);
        now[40] = [2.0, 2.0, 6.0];
        let change = Change::between(&was, &now);
        let over: Vec<usize> = (0..100).filter(|&i| change.covered(was[i], now[i])).collect();
        assert_eq!(over, (0..20).chain([40]).collect::<Vec<_>>());
        // a little light on one pixel is no cover
        let still = Change::between(&was, &was);
        assert!(!still.covered(face, [30.0, 26.0, 44.0]) && still.covered(letter, [120.0, 20.0, 200.0]));
    }

    #[test]
    fn what_was_painted_is_laid_back_with_its_holes_closed() {
        let mut img = Rgb8::new(WIDE, 640, 3);
        let mut f = Front::new();
        f.before(|_| [10.0; 3]);
        // a square of 9 by 9 with a dark dot in it, a wide board with a dark line along it, and a lone spark
        let y0 = ROWS.0 + 10;
        let square = |x: i32, y: i32| (40..49).contains(&x) && (y0..y0 + 9).contains(&y) && (x, y) != (44, y0 + 4);
        let board =
            |x: i32, y: i32| (100..180).contains(&x) && (y0..y0 + 12).contains(&y) && !(y0 + 4..y0 + 8).contains(&y);
        let thing = |x: i32, y: i32| square(x, y) || board(x, y);
        let spark = |x: i32, y: i32| (x, y) == (200, y0);
        f.after(|p| {
            let (x, y) = ((p % WIDE) as i32, (p / WIDE) as i32);
            if thing(x, y) || spark(x, y) {
                [250.0, 40.0, 40.0]
            } else {
                [10.0; 3]
            }
        });
        for y in y0..y0 + 12 {
            for x in 40..180 {
                put(&mut img, x, y, [250, 40, 40]);
            }
        }
        let kept = f.take(&img);
        assert_eq!(kept.len(), 81 + 80 * 12);
        let mut signs = Rgb8::new(WIDE, 640, 3);
        lay(&mut signs, &kept);
        assert_eq!(signs.px(44, (y0 + 4) as usize), [250, 40, 40]);
        assert_eq!(signs.px(200, y0 as usize), [0, 0, 0]);
    }
}
