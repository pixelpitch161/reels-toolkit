//! The cover in relief (the Bar Fight look plan; look spike 2's `Cover`): the page's ink as a heightfield at a picture
//! time, which the lit page stands up, bevels, glosses and casts shadows from ([`super::lit`]).
//!
//! - The mask is the ink at [`FS`] samples a page unit, each sample ink where its middle is: the cover as printed
//!   (`CoverPiece::contains`), then the page's steps up to the picture's time in the order the engine applies them, a
//!   turn's tears (each cuts the samples inside its bites' chipped edges, [`super::bites`]) then its writes (each
//!   inks its piece's samples), then the cover being written now (growing from 0.6 of its size to all of it over an
//!   eighth and rising as it grows, as [`super::shots`] writes it), and over all the rests: a popped ball's quarter
//!   rest at its spot, from half a beat after the hit that popped it ([`super::balls`] times it so), raised in ink
//!   like a note.
//! - Its height is the mask box-blurred at a radius of 2 samples, twice; its soft copy, for the notes' shadows and
//!   their ambient occlusion, at a radius of 5, three times. Each reads 0 to 1.
//!
//! [`Relief::new`] makes the printed mask and each step's samples once; [`Relief::at`] works a frame's [`Fields`] out
//! inside the page rectangle the frame sees, padded by the blurs' reach. The blurs add whole numbers, so a frame's
//! fields are the whole page's to the bit, whatever rectangle it asks for, in any order and on any thread. The
//! mini-map's page is flat, so it takes the mask alone, shared out over its pixels ([`Relief::small`]).

use bf_barfight::Match;
use bf_barfight::page::{BALL_R, CoverPiece, PAGE_H, PAGE_W};

use super::bites::{Bite, Bites};
use super::looks::REST;
use super::paper;
use crate::config::ease;
use crate::img::Img;

/// Samples a page unit.
pub(crate) const FS: f64 = 2.0;
/// How high the ink stands at its full height, in page units.
pub(crate) const NOTE_H: f64 = 9.0;
/// How steeply the ink's normal leans for its height's slope.
pub(crate) const BEVEL_K: f64 = 9.0;
/// The ink's colour before light.
pub(crate) const INK_ALB: [f64; 3] = [26.0, 22.0, 34.0];

/// The page's samples across and down.
const COLS: usize = (PAGE_W * FS) as usize;
const ROWS: usize = (PAGE_H * FS) as usize;
/// The height's blur and the soft copy's: each a radius in samples and how many passes.
const HEIGHT: (usize, usize) = (2, 2);
const SOFT: (usize, usize) = (5, 3);
/// How far the blurs reach, in samples: the soft copy of a sample hangs on the mask this far round it (the height's
/// on less).
const REACH: usize = SOFT.0 * SOFT.1;
/// A full sample of ink.
const FULL: u8 = 255;
/// A rest's glyph: its size, a share of the ball's radius (as [`super::balls`] draws it); its stroke's half width, a
/// share of its size, and the half of its ink edge (page units).
const REST_SIZE: f64 = 0.8;
const REST_HALF: (f64, f64) = (0.12, 1.0);

/// A run of mask samples along a row: its row, its first column and the column after its last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Run {
    j: u32,
    i0: u32,
    i1: u32,
}

/// The samples (whose middles) a shape holds, as runs along rows.
#[derive(Clone, Debug, Default)]
struct Runs(Vec<Run>);

impl Runs {
    /// The samples whose middles `inside` holds, of those whose middles lie in the page box `[x0, y0, x1, y1]`.
    fn of([x0, y0, x1, y1]: [f64; 4], inside: impl Fn(f64, f64) -> bool) -> Runs {
        let mut runs = Vec::new();
        let Some([i0, j0, i1, j1]) = cut(x0 * FS - 0.5, y0 * FS - 0.5, x1 * FS + 0.5, y1 * FS + 0.5) else {
            return Runs(runs);
        };
        for j in j0..j1 {
            let y = (j as f64 + 0.5) / FS;
            let mut from = None;
            for i in i0..=i1 {
                let ink = i < i1 && inside((i as f64 + 0.5) / FS, y);
                match (ink, from) {
                    (true, None) => from = Some(i),
                    (false, Some(f)) => {
                        runs.push(Run {
                            j: j as u32,
                            i0: f as u32,
                            i1: i as u32,
                        });
                        from = None;
                    }
                    _ => {}
                }
            }
        }
        Runs(runs)
    }

    /// Each sample of its runs within the box `held` (columns and rows, the first and one past the last) as `put`
    /// makes it, on `mask` (that box's samples, row by row).
    fn apply(&self, mask: &mut [u8], held: [usize; 4], put: impl Fn(u8) -> u8) {
        let [a0, b0, a1, b1] = held;
        let w = a1 - a0;
        for r in &self.0 {
            let (j, i0, i1) = (r.j as usize, (r.i0 as usize).max(a0), (r.i1 as usize).min(a1));
            if j < b0 || j >= b1 || i0 >= i1 {
                continue;
            }
            for v in &mut mask[(j - b0) * w + i0 - a0..(j - b0) * w + i1 - a0] {
                *v = put(*v);
            }
        }
    }
}

/// The samples from (`fx0`, `fy0`) to (`fx1`, `fy1`) (sample coordinates, a sample's middle at its index and a half)
/// cut to the page: the columns and rows whose middles lie inside, the first and one past the last. `None` where that
/// is nothing.
fn cut(fx0: f64, fy0: f64, fx1: f64, fy1: f64) -> Option<[usize; 4]> {
    if !(fx0.is_finite() && fy0.is_finite() && fx1.is_finite() && fy1.is_finite()) {
        return None;
    }
    let i0 = fx0.floor().clamp(0.0, COLS as f64) as usize;
    let j0 = fy0.floor().clamp(0.0, ROWS as f64) as usize;
    let i1 = (fx1.ceil() + 1.0).clamp(0.0, COLS as f64) as usize;
    let j1 = (fy1.ceil() + 1.0).clamp(0.0, ROWS as f64) as usize;
    (i1 > i0 && j1 > j0).then_some([i0, j0, i1, j1])
}

/// A step of the page's story, as the relief takes it.
enum Step {
    /// A tear landing at `t`: from then its bites' samples are cut.
    Tear { t: f64, runs: Runs },
    /// A piece written at `t`: being written for an eighth, then its samples are ink.
    Write { t: f64, piece: CoverPiece, runs: Runs },
}

/// The match's cover as it stands at any time: the printed mask, the steps that change it, and the rests.
pub(crate) struct Relief {
    /// The printed mask, the page's samples row by row.
    printed: Vec<u8>,
    /// The tears and the written pieces in the order the engine applies them: each turn's tears, then its writes.
    steps: Vec<Step>,
    /// The rests: from when each stands, its samples.
    rests: Vec<(f64, Runs)>,
    /// An eighth of a bar, in seconds: how long a piece takes to be written.
    eighth: f64,
}

impl Relief {
    /// The relief of the match `m`, whose bites are `bites`: its printed mask, each tear's samples (inside any of its
    /// bites' edges: the union's), each written piece's and each rest's.
    pub(crate) fn new(m: &Match, bites: &Bites) -> Relief {
        let mut printed = vec![0u8; COLS * ROWS];
        let page = [0, 0, COLS, ROWS];
        for piece in &m.cover {
            piece_runs(piece, 1.0).apply(&mut printed, page, |_| FULL);
        }
        let (mut steps, mut j) = (Vec::new(), 0);
        for (k, turn) in m.turns.iter().enumerate() {
            while j < bites.len() && bites.tear(j).turn == k {
                let tear = bites.tear(j);
                let runs = tear.bites.iter().flat_map(|b| bite_runs(b).0).collect();
                steps.push(Step::Tear {
                    t: tear.t(),
                    runs: Runs(runs),
                });
                j += 1;
            }
            for w in &turn.writes {
                steps.push(Step::Write {
                    t: w.t,
                    piece: w.piece,
                    runs: piece_runs(&w.piece, 1.0),
                });
            }
        }
        // a ball's rest from half a beat after the first hit that popped it, as its life keeps it
        let half = m.clock.bar / 8.0;
        let mut pops = vec![None; m.balls.len()];
        for h in m.turns.iter().flat_map(|turn| &turn.hits).filter(|h| h.popped) {
            pops[h.ball].get_or_insert(h.t);
        }
        let rests = (m.balls.iter().zip(pops))
            .filter_map(|(b, pop)| pop.map(|t| (t + half, rest_runs(b.x, b.y))))
            .collect();
        Relief {
            printed,
            steps,
            rests,
            eighth: m.clock.bar / 8.0,
        }
    }

    /// The fields of the relief at the picture's time `p` within the page rectangle `rect` (left, top, right and
    /// bottom, page units): the mask as the steps due by then left it, with the pieces being written and the rests
    /// standing, and its height and soft copy, worked out within `rect` padded by the blurs' reach. They are the whole
    /// page's within `rect`; outside it everything reads as bare paper.
    pub(crate) fn at(&self, p: f64, rect: [f64; 4]) -> Fields {
        let [x0, y0, x1, y1] = rect;
        let (x0, x1, y0, y1) = (x0.min(x1), x0.max(x1), y0.min(y1), y0.max(y1));
        // the samples a lookup in the rectangle reads, and the mask the blurs need round them
        let Some(valid) = cut(x0 * FS - 0.5, y0 * FS - 0.5, x1 * FS - 0.5, y1 * FS - 0.5) else {
            return Fields::empty();
        };
        let near = [
            valid[0].saturating_sub(REACH),
            valid[1].saturating_sub(REACH),
            (valid[2] + REACH).min(COLS),
            (valid[3] + REACH).min(ROWS),
        ];
        Fields::of(valid, near, &self.mask(p, near))
    }

    /// The ink's share of each square of `n` by `n` samples at the picture's time `p`, 0 to 1, over the whole page: a
    /// pixel a square, the first at the page's corner (a square over the page's right or bottom edge shares what it
    /// holds of the page). It is the mask's own, no blur worked out, so the mini-map shows the cover as it stands for
    /// next to nothing.
    pub(crate) fn small(&self, p: f64, n: usize) -> Img<f32> {
        let mask = self.mask(p, [0, 0, COLS, ROWS]);
        let (w, h) = (COLS.div_ceil(n), ROWS.div_ceil(n));
        let mut out = Vec::with_capacity(w * h);
        for band in mask.chunks(n * COLS) {
            let mut held = vec![(0u32, 0u32); w];
            for row in band.as_chunks::<COLS>().0 {
                for ((ink, of), square) in held.iter_mut().zip(row.chunks(n)) {
                    *ink += square.iter().map(|&v| u32::from(v > FULL / 2)).sum::<u32>();
                    *of += square.len() as u32;
                }
            }
            out.extend(held.iter().map(|&(ink, of)| ink as f32 / of as f32));
        }
        Img::from_vec(w, h, 1, out)
    }

    /// The mask at the picture's time `p` within the box `near` (columns and rows, the first and one past the last),
    /// row by row: the printed cover as the steps due by then left it, the pieces being written and the rests.
    fn mask(&self, p: f64, near: [usize; 4]) -> Vec<u8> {
        let mut mask = Vec::with_capacity((near[2] - near[0]) * (near[3] - near[1]));
        for j in near[1]..near[3] {
            mask.extend_from_slice(&self.printed[j * COLS + near[0]..j * COLS + near[2]]);
        }
        let mut writing = Vec::new();
        for step in &self.steps {
            match step {
                Step::Tear { t, runs } if *t <= p => runs.apply(&mut mask, near, |_| 0),
                Step::Write { t, runs, .. } if *t + self.eighth <= p => runs.apply(&mut mask, near, |_| FULL),
                Step::Write { t, piece, .. } if *t <= p => writing.push((ease((p - t) / self.eighth), piece)),
                _ => {}
            }
        }
        // the cover being written over all: grown about its anchor, as high as it has come
        for (u, piece) in writing {
            let v = (u * f64::from(FULL)).round() as u8;
            piece_runs(piece, 0.6 + 0.4 * u).apply(&mut mask, near, |m| m.max(v));
        }
        for (t, runs) in &self.rests {
            if *t <= p {
                runs.apply(&mut mask, near, |_| FULL);
            }
        }
        mask
    }
}

/// The samples of the piece grown `k` times about its anchor.
fn piece_runs(piece: &CoverPiece, k: f64) -> Runs {
    let r = paper::reach(piece) * k;
    let (px, py) = (piece.x, piece.y);
    Runs::of([px - r, py - r, px + r, py + r], |x, y| {
        piece.contains(px + (x - px) / k, py + (y - py) / k)
    })
}

/// The samples inside the bite's chipped edge: all within its nearest reach, none past its furthest, and between them
/// as its edge says.
fn bite_runs(b: &Bite) -> Runs {
    let (inner, outer) = (b.inner(), b.reach());
    Runs::of([b.x - outer, b.y - outer, b.x + outer, b.y + outer], |x, y| {
        let (dx, dy) = (x - b.x, y - b.y);
        let d2 = dx * dx + dy * dy;
        d2 < inner * inner || (d2 < outer * outer && b.edge(x, y) < 0.0)
    })
}

/// The samples of a quarter rest standing at the page point (`cx`, `cy`): the rest glyph's stroke at the size a ball's
/// radius makes it, with its ink edge.
fn rest_runs(cx: f64, cy: f64) -> Runs {
    let size = REST_SIZE * BALL_R;
    let half = REST_HALF.0 * size + REST_HALF.1;
    let pts: Vec<(f64, f64)> = REST.iter().map(|[u, v]| (cx + size * u, cy + size * v)).collect();
    let r = size * 1.1 + half;
    Runs::of([cx - r, cy - r, cx + r, cy + r], |x, y| {
        pts.windows(2).any(|ab| {
            let ((ax, ay), (bx, by)) = (ab[0], ab[1]);
            let (vx, vy) = (bx - ax, by - ay);
            let l2 = (vx * vx + vy * vy).max(1e-12);
            let u = (((x - ax) * vx + (y - ay) * vy) / l2).clamp(0.0, 1.0);
            let (ex, ey) = (x - ax - u * vx, y - ay - u * vy);
            ex * ex + ey * ey <= half * half
        })
    })
}

/// The relief's fields for a frame ([`Relief::at`]): its mask, height and soft copy over the samples the frame reads.
pub(crate) struct Fields {
    /// The samples it answers for (columns and rows, the first and one past the last): the frame's rectangle.
    valid: [usize; 4],
    /// The samples it holds: the ink near the valid ones, with the blurs' reach round it. Every other sample is 0.
    held: [usize; 4],
    mask: Vec<u8>,
    height: Vec<u32>,
    soft: Vec<u32>,
}

/// A full sample's height and soft copy, as the blurs' whole sums hold them: a full sample of ink times each pass's
/// square of samples.
const HEIGHT_FULL: f64 = 255.0 * 625.0;
const SOFT_FULL: f64 = 255.0 * 1_771_561.0;

impl Fields {
    /// Fields that see no page: bare paper everywhere.
    fn empty() -> Fields {
        Fields {
            valid: [0; 4],
            held: [0; 4],
            mask: Vec::new(),
            height: Vec::new(),
            soft: Vec::new(),
        }
    }

    /// The fields of `mask` (the samples of the box `near`, row by row) for the samples `valid`: the ink's box within
    /// `near`, and the blurs over it and their reach (the samples past its edges 0, as past the page's).
    fn of(valid: [usize; 4], near: [usize; 4], mask: &[u8]) -> Fields {
        let w = near[2] - near[0];
        // the box of the ink
        let (mut lo, mut hi) = ([usize::MAX; 2], [0; 2]);
        for (j, row) in mask.chunks_exact(w.max(1)).enumerate() {
            if let (Some(a), Some(b)) = (row.iter().position(|&v| v > 0), row.iter().rposition(|&v| v > 0)) {
                lo = [lo[0].min(a), lo[1].min(j)];
                hi = [hi[0].max(b + 1), hi[1].max(j + 1)];
            }
        }
        if lo[0] == usize::MAX {
            return Fields {
                valid,
                ..Fields::empty()
            };
        }
        let held = [
            (near[0] + lo[0]).saturating_sub(REACH).max(near[0]),
            (near[1] + lo[1]).saturating_sub(REACH).max(near[1]),
            (near[0] + hi[0] + REACH).min(near[2]),
            (near[1] + hi[1] + REACH).min(near[3]),
        ];
        let (hw, hh) = (held[2] - held[0], held[3] - held[1]);
        let mut held_mask = Vec::with_capacity(hw * hh);
        for j in held[1]..held[3] {
            let at = (j - near[1]) * w + held[0] - near[0];
            held_mask.extend_from_slice(&mask[at..at + hw]);
        }
        let wide: Vec<u32> = held_mask.iter().map(|&v| u32::from(v)).collect();
        Fields {
            valid,
            held,
            height: blurred(&wide, hw, hh, HEIGHT),
            soft: blurred(&wide, hw, hh, SOFT),
            mask: held_mask,
        }
    }

    /// Whether the page point (`x`, `y`) is ink: the mask there, between its samples, half full or more.
    pub(crate) fn ink(&self, x: f64, y: f64) -> bool {
        self.lerp(&self.mask, x, y) >= f64::from(FULL) / 2.0
    }

    /// How high the ink stands at the page point (`x`, `y`), from 0 to 1.
    pub(crate) fn height(&self, x: f64, y: f64) -> f64 {
        self.lerp(&self.height, x, y) / HEIGHT_FULL
    }

    /// The soft copy of the ink at the page point (`x`, `y`), from 0 to 1: how much ink lies round it, the nearer the
    /// more.
    pub(crate) fn soft(&self, x: f64, y: f64) -> f64 {
        self.lerp(&self.soft, x, y) / SOFT_FULL
    }

    /// The samples `v` (of the held box, row by row) at the page point (`x`, `y`), between the four round it; 0 past
    /// the valid samples and the held ones.
    fn lerp<T: Copy + Into<f64>>(&self, v: &[T], x: f64, y: f64) -> f64 {
        let (fx, fy) = (x * FS - 0.5, y * FS - 0.5);
        if !(fx.is_finite() && fy.is_finite()) {
            return 0.0;
        }
        let (i, j) = (fx.floor(), fy.floor());
        let (ax, ay) = (fx - i, fy - j);
        let at = |i: f64, j: f64| -> f64 {
            let inside = |n: f64, a: usize, b: usize| n >= a as f64 && n < b as f64;
            let ([v0, w0, v1, w1], [h0, k0, h1, k1]) = (self.valid, self.held);
            if !(inside(i, v0, v1) && inside(j, w0, w1) && inside(i, h0, h1) && inside(j, k0, k1)) {
                return 0.0;
            }
            v[(j as usize - k0) * (h1 - h0) + i as usize - h0].into()
        };
        let top = at(i, j) * (1.0 - ax) + at(i + 1.0, j) * ax;
        let bottom = at(i, j + 1.0) * (1.0 - ax) + at(i + 1.0, j + 1.0) * ax;
        top * (1.0 - ay) + bottom * ay
    }
}

/// `v` (`w` by `h`, row by row) box-blurred `passes` times at a radius of `r` samples: each pass sums the square of
/// samples `2r + 1` on a side round each, across and then down, those past the edges 0. The sums are whole numbers,
/// so the same samples give the same bits wherever the box lies.
fn blurred(v: &[u32], w: usize, h: usize, (r, passes): (usize, usize)) -> Vec<u32> {
    let mut a = v.to_vec();
    let mut b = vec![0u32; w * h];
    for _ in 0..passes {
        for (src, dst) in a.chunks_exact(w).zip(b.chunks_exact_mut(w)) {
            let mut acc: u32 = src[..(r + 1).min(w)].iter().sum();
            for i in 0..w {
                dst[i] = acc;
                if i + r + 1 < w {
                    acc += src[i + r + 1];
                }
                if i >= r {
                    acc -= src[i - r];
                }
            }
        }
        let mut acc = vec![0u32; w];
        for row in b.chunks_exact(w).take(r + 1) {
            for (s, &v) in acc.iter_mut().zip(row) {
                *s += v;
            }
        }
        for j in 0..h {
            a[j * w..(j + 1) * w].copy_from_slice(&acc);
            if j + r + 1 < h {
                for (s, &v) in acc.iter_mut().zip(&b[(j + r + 1) * w..(j + r + 2) * w]) {
                    *s += v;
                }
            }
            if j >= r {
                for (s, &v) in acc.iter_mut().zip(&b[(j - r) * w..(j - r + 1) * w]) {
                    *s -= v;
                }
            }
        }
    }
    a
}

#[cfg(test)]
mod tests {
    use super::super::tests::MATCHES;
    use super::*;

    #[test]
    fn the_blurs_are_box_blurs() {
        // a small mask of scattered ink against the blur worked out by hand: each pass the mean of the square round
        // each sample, those past the edges 0
        let (w, h) = (23, 17);
        let v: Vec<u32> = (0..w * h).map(|k| if (k * 7919) % 13 < 4 { 255 } else { 0 }).collect();
        for (r, passes) in [HEIGHT, SOFT] {
            let got = blurred(&v, w, h, (r, passes));
            let mut want: Vec<f64> = v.iter().map(|&x| f64::from(x)).collect();
            for _ in 0..passes {
                let mut across = vec![0.0; w * h];
                for j in 0..h {
                    for i in 0..w {
                        across[j * w + i] = (i.saturating_sub(r)..(i + r + 1).min(w)).map(|k| want[j * w + k]).sum();
                    }
                }
                for j in 0..h {
                    for i in 0..w {
                        want[j * w + i] = (j.saturating_sub(r)..(j + r + 1).min(h))
                            .map(|k| across[k * w + i])
                            .sum();
                    }
                }
            }
            assert!(got.iter().zip(&want).all(|(&g, &x)| f64::from(g) == x), "radius {r}");
        }
    }

    #[test]
    fn a_frames_fields_are_the_whole_pages() {
        // at the end of three matches, each field at points in a small rectangle (one at the page's corner, one round
        // its middle) the same, to the bit, as the whole page's there
        for m in MATCHES.iter().take(3) {
            let relief = Relief::new(m, &Bites::new(m));
            let p = f64::INFINITY;
            let whole = relief.at(p, [0.0, 0.0, PAGE_W, PAGE_H]);
            for rect in [[-30.0, -20.0, 60.0, 50.0], [300.0, 250.0, 420.0, 400.0]] {
                let part = relief.at(p, rect);
                let [x0, y0, x1, y1] = rect;
                for i in 0..=96 {
                    for j in 0..=96 {
                        let (x, y) = (
                            x0 + (x1 - x0) * f64::from(i) / 96.0,
                            y0 + (y1 - y0) * f64::from(j) / 96.0,
                        );
                        assert_eq!(part.ink(x, y), whole.ink(x, y), "({x}, {y})");
                        assert_eq!(part.height(x, y).to_bits(), whole.height(x, y).to_bits(), "({x}, {y})");
                        assert_eq!(part.soft(x, y).to_bits(), whole.soft(x, y).to_bits(), "({x}, {y})");
                    }
                }
            }
        }
    }

    #[test]
    fn a_small_page_shares_the_mask_out() {
        // as a piece is written and at a match's end: each pixel of the page 15 samples to a pixel (the mini-map's)
        // holds the ink's share of its samples, the last row of what the page has left there
        let m = &MATCHES[0];
        let relief = Relief::new(m, &Bites::new(m));
        let writing = (m.turns.iter().flat_map(|turn| &turn.writes).next()).map_or(1.0, |w| w.t + m.clock.bar / 16.0);
        for p in [writing, f64::INFINITY] {
            let (small, whole) = (relief.small(p, 15), relief.at(p, [0.0, 0.0, PAGE_W, PAGE_H]));
            assert_eq!((small.w, small.h), (96, 86));
            for y in 0..small.h {
                for x in 0..small.w {
                    let samples =
                        (15 * y..(15 * y + 15).min(ROWS)).flat_map(|j| (15 * x..15 * x + 15).map(move |i| (i, j)));
                    let on: Vec<bool> = samples
                        .map(|(i, j)| whole.ink((i as f64 + 0.5) / FS, (j as f64 + 0.5) / FS))
                        .collect();
                    let share = on.iter().filter(|&&ink| ink).count() as f32 / on.len() as f32;
                    assert_eq!(small.px(x, y)[0], share, "({x}, {y}) at {p}");
                }
            }
        }
    }
}
