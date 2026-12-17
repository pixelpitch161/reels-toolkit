//! The page as printed (design 5.2, one look: paper and ink): paper with a faint fibre drawn from the match's seed, five
//! staff systems across it (lines 9 apart) with bar lines every 180 and a treble clef at each system's start, and the
//! cover in ink, each piece the exact shape the engine's cover has ([`CoverPiece::contains`]). Round the page is the
//! desk.
//!
//! The page is drawn once, at two pixels a unit (1440 by 1280), smoothed at every edge, and kept with its halvings down
//! to 180 by 160 (a mip pyramid). A frame samples it through the camera from the two halvings nearest its zoom,
//! bilinear in each and mixed between them (trilinear), so the thin staff lines neither shimmer nor pop as the camera
//! glides. At zoom 0.5 a frame is the 360 by 320 halving itself, pixel for pixel.
//!
//! The page is also drawn bitten, with the same pyramid: as it is once every piece of cover has had its ink taken away,
//! the page under each piece left with a light grey smudge (the paper and its staves greyed a little toward the ink, in
//! soft blotches from the match's seed). Where a bite takes a note's ink away, a frame's pixels there move from the
//! printed page to the bitten one ([`Paper::unink`]): a bitten note shows the paper with a smudge, smooth at the note's
//! own edge, what is drawn over it stays, and off the notes the page stays as printed.

use bf_barfight::page::{CoverPiece, PAGE_H, PAGE_W, PieceKind};
use bf_core::dmath;
use bf_core::rng::Generator;

use crate::config::{H, W, ss};
use crate::img::{Img, Rgb8};

/// The paper.
pub const PAPER: [u8; 3] = [244, 236, 218];
/// The ink of the staves, the clefs and the cover.
pub const INK: [u8; 3] = [30, 26, 38];
/// The desk round the page.
pub const DESK: [u8; 3] = [34, 30, 44];

/// Pixels a page unit at the pyramid's base.
const PX: f64 = 2.0;
/// The halvings kept below the base: 720 by 640, 360 by 320 (zoom 0.5) and 180 by 160.
const HALVINGS: usize = 3;
/// The staff systems' top lines, down the page: each system's middle line on a row of the cover's candidates
/// (`bf_barfight::page::cover_pieces`: 96 + 108 r), so the big notes sit on the staves.
const STAFF_TOPS: [f64; 5] = [78.0, 186.0, 294.0, 402.0, 510.0];
/// How far apart a staff's five lines are.
const LINE_GAP: f64 = 9.0;
/// Where the staves start and end across the page.
const STAFF_X: [f64; 2] = [12.0, 708.0];
/// How far apart the bar lines are.
const BAR_EVERY: f64 = 180.0;
/// A staff line's width, and its ink's strength.
const LINE: (f64, f32) = (1.2, 0.32);
/// A bar line's width (the system's ends' too), and its ink's strength.
const BAR_LINE: (f64, f32) = (1.5, 0.34);
/// The clefs' ink's strength.
const CLEF_INK: f32 = 0.55;
/// Where a clef's stem stands, across the page.
const CLEF_X: f64 = 30.0;
/// The fibre: how many strands and specks the page has.
const FIBRES: (u32, u32) = (2600, 700);
/// The fibre's darker and lighter strands, and the specks.
const FIBRE_TONES: [[u8; 3]; 3] = [[205, 192, 162], [252, 249, 240], [190, 176, 146]];
/// The smudge a bite leaves where it takes the cover's ink away: how far it greys the page toward the ink, from its
/// lightest blotches to its darkest (on bare paper a light grey, 145 to 179 levels of luma lighter than the ink and 29
/// to 62 darker than the paper).
const SMUDGE: [f64; 2] = [0.14, 0.30];
/// How far apart the smudge's blotches are, in page units.
const BLOTCH: f64 = 6.0;

/// A treble clef's stroke, in staff spaces from the G line (its second line from the bottom) at the clef's stem, x
/// across and y down: points the stroke passes through smoothly, each with its half width. It runs from the tail's
/// end, up the stem, round the top loop, down across to the body and round it, and spirals in to end on the G line.
const CLEF: [[f64; 3]; 28] = [
    [-0.55, 2.05, 0.10],
    [-0.45, 2.45, 0.11],
    [-0.05, 2.55, 0.12],
    [0.22, 2.15, 0.12],
    [0.22, 1.40, 0.12],
    [0.14, 0.40, 0.12],
    [0.08, -0.80, 0.12],
    [0.12, -2.00, 0.12],
    [0.30, -3.20, 0.13],
    [0.55, -4.10, 0.12],
    [0.48, -4.65, 0.10],
    [0.15, -4.75, 0.09],
    [-0.20, -4.30, 0.10],
    [-0.30, -3.55, 0.14],
    [-0.10, -2.85, 0.20],
    [-0.55, -2.05, 0.24],
    [-0.95, -1.15, 0.24],
    [-1.05, -0.15, 0.22],
    [-0.75, 0.75, 0.18],
    [0.10, 1.10, 0.13],
    [0.85, 0.75, 0.12],
    [1.12, -0.05, 0.14],
    [0.85, -0.85, 0.15],
    [0.15, -1.10, 0.13],
    [-0.45, -0.70, 0.11],
    [-0.50, -0.05, 0.10],
    [-0.10, 0.25, 0.09],
    [0.30, 0.05, 0.08],
];
/// The round blob at the end of a clef's tail, its radius in staff spaces.
const CLEF_BLOB: f64 = 0.22;

/// The printed page: its pyramid, and the bitten page's.
pub(crate) struct Paper {
    /// The page at two pixels a unit, then each halving: 1440 by 1280 down to 180 by 160.
    levels: Vec<Level>,
    /// The page with all its cover's ink taken away, the same way: where the cover was, the page under it with a
    /// smudge.
    bitten: Vec<Level>,
    /// The smudge's blotches.
    blotches: Blotches,
}

/// How the camera sees the pyramid: the level nearest its zoom and, between two, the next one down, each with its
/// weight and where each screen column and row samples it ([`Level::axis`]).
pub(crate) struct Lens {
    parts: Vec<Part>,
}

/// A level as a [`Lens`] samples it.
struct Part {
    level: usize,
    weight: f32,
    cols: Vec<(usize, f32)>,
    rows: Vec<(usize, f32)>,
}

/// Soft blotches over the page, from the match's seed: a value from 0 to 1 at each page point, smooth between random
/// values on a lattice [`BLOTCH`] units apart.
struct Blotches {
    cols: usize,
    rows: usize,
    values: Vec<f64>,
}

/// A level of the pyramid: RGB with a pixel of desk round it, so sampling past the page's edge fades to the desk.
struct Level {
    /// Its size, without the desk round it.
    w: usize,
    h: usize,
    /// Pixels a page unit.
    scale: f64,
    /// `(w + 2) x (h + 2)` RGB samples, row-major: the page's pixel (x, y) is at (x + 1, y + 1).
    px: Vec<u8>,
}

impl Paper {
    /// The page of a match with the seed `seed` and the cover `cover`, printed and halved, and bitten and halved.
    pub(crate) fn new(seed: u64, cover: &[CoverPiece]) -> Paper {
        let mut c = Canvas::new((PAGE_W * PX) as usize, (PAGE_H * PX) as usize, PAPER);
        fibre(&mut c, seed);
        staves(&mut c);
        let blotches = Blotches::new(seed);
        let mut bitten = c.clone();
        smudge(&mut bitten, cover, &blotches);
        for piece in cover {
            print(&mut c, piece);
        }
        Paper {
            levels: Level::pyramid(&c),
            bitten: Level::pyramid(&bitten),
            blotches,
        }
    }

    /// How the camera `view` (`cx`, `cy`, `z`) sees the pyramid: the level that spans as many base pixels as a screen
    /// pixel does, between two levels each by how near it is. `None` for a view that sees no page.
    pub(crate) fn lens(&self, view: (f64, f64, f64)) -> Option<Lens> {
        let (cx, cy, z) = view;
        if !(z > 0.0 && z.is_finite() && cx.is_finite() && cy.is_finite()) {
            return None;
        }
        // how many base pixels a screen pixel spans, as a level: 0 at zoom 2, 2 at zoom 0.5
        let last = (self.levels.len() - 1) as f64;
        let lod = dmath::log2(PX / z).clamp(0.0, last);
        let lo = lod.floor();
        let f = (lod - lo) as f32;
        let lo = lo as usize;
        let part = |level: usize, weight: f32| {
            let l = &self.levels[level];
            Part {
                level,
                weight,
                cols: l.axis(W, cx, z, l.w),
                rows: l.axis(H, cy, z, l.h),
            }
        };
        let mut parts = vec![part(lo, 1.0 - f)];
        if f > 1e-6 {
            parts.push(part(lo + 1, f));
        }
        Some(Lens { parts })
    }

    /// The page through the camera `view` (`cx`, `cy`, `z`), 360 by 640: each pixel samples the page point under its
    /// middle ([`super::camera::to_page`]) from the two levels nearest the zoom; past the page it is the desk.
    pub(crate) fn view(&self, view: (f64, f64, f64)) -> Rgb8 {
        Paper::view_of(&self.levels, self.lens(view))
    }

    /// The bitten page through the camera `view`, as [`Paper::view`] sees the printed one.
    #[cfg(test)]
    pub(crate) fn bitten_view(&self, view: (f64, f64, f64)) -> Rgb8 {
        Paper::view_of(&self.bitten, self.lens(view))
    }

    /// The pyramid `levels` through `lens`: the desk where it sees no page.
    fn view_of(levels: &[Level], lens: Option<Lens>) -> Rgb8 {
        let Some(lens) = lens else {
            return Img::filled(W, H, &DESK);
        };
        let mut acc = vec![0.0_f32; W * H * 3];
        for part in &lens.parts {
            levels[part.level].sample(part, &mut acc);
        }
        let px = acc.iter().map(|&v| (v + 0.5).clamp(0.0, 255.0) as u8).collect();
        Img::from_vec(W, H, 3, px)
    }

    /// What taking the cover's ink away does to the screen pixel (`x`, `y`) seen through `lens`: the bitten page there
    /// less the printed page, a channel at a time. Where none of the cover's ink reaches the pixel, nothing (0 in
    /// each).
    pub(crate) fn unink(&self, lens: &Lens, x: usize, y: usize) -> [f32; 3] {
        let (mut printed, mut bitten) = ([0.0_f32; 3], [0.0_f32; 3]);
        for part in &lens.parts {
            let (col, row) = (part.cols[x], part.rows[y]);
            self.levels[part.level].add_at(col, row, part.weight, &mut printed);
            self.bitten[part.level].add_at(col, row, part.weight, &mut bitten);
        }
        std::array::from_fn(|k| bitten[k] - printed[k])
    }

    /// The smudge where a bite takes away cover written on the page (which the page does not print) at the page point
    /// (`x`, `y`): the paper greyed toward the ink as the bitten page's smudge is there.
    pub(crate) fn smudge(&self, x: f64, y: f64) -> [f64; 3] {
        let k = self.blotches.smudge(x, y);
        std::array::from_fn(|c| {
            let (paper, ink) = (f64::from(PAPER[c]), f64::from(INK[c]));
            paper + (ink - paper) * k
        })
    }
}

impl Blotches {
    /// The blotches of the match with the seed `seed`.
    fn new(seed: u64) -> Blotches {
        let (cols, rows) = ((PAGE_W / BLOTCH) as usize + 2, (PAGE_H / BLOTCH) as usize + 2);
        let mut rng = Generator::from_seq(&[seed, 0x5D6E]);
        let values = (0..cols * rows).map(|_| rng.random()).collect();
        Blotches { cols, rows, values }
    }

    /// Their value at the page point (`x`, `y`), 0 to 1: the lattice's four values round it, mixed smoothly. Off the
    /// page, the nearest edge's.
    fn at(&self, x: f64, y: f64) -> f64 {
        let u = (x / BLOTCH).clamp(0.0, (self.cols - 2) as f64);
        let v = (y / BLOTCH).clamp(0.0, (self.rows - 2) as f64);
        let (i, j) = (u.floor(), v.floor());
        let (fx, fy) = (ss(0.0, 1.0, u - i), ss(0.0, 1.0, v - j));
        let (i, j) = (i as usize, j as usize);
        let at = |i: usize, j: usize| self.values[j * self.cols + i];
        let top = at(i, j) + (at(i + 1, j) - at(i, j)) * fx;
        let bottom = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * fx;
        top + (bottom - top) * fy
    }

    /// How far the smudge greys the page toward the ink at the page point (`x`, `y`).
    fn smudge(&self, x: f64, y: f64) -> f64 {
        let [light, dark] = SMUDGE;
        light + (dark - light) * self.at(x, y)
    }
}

impl Level {
    /// The canvas's pyramid: the canvas as the base level, then each halving.
    fn pyramid(c: &Canvas) -> Vec<Level> {
        let mut levels = vec![Level::of(c)];
        for _ in 0..HALVINGS {
            let half = levels[levels.len() - 1].halved();
            levels.push(half);
        }
        levels
    }

    /// The base level: the canvas rounded to bytes, with the desk round it.
    fn of(c: &Canvas) -> Level {
        let mut level = Level::desk(c.w, c.h, PX);
        for y in 0..c.h {
            for x in 0..c.w {
                let (i, o) = ((y * c.w + x) * 3, level.at(x, y));
                for k in 0..3 {
                    level.px[o + k] = (c.px[i + k] + 0.5).clamp(0.0, 255.0) as u8;
                }
            }
        }
        level
    }

    /// A level of `w` by `h` at `scale` pixels a unit, all desk.
    fn desk(w: usize, h: usize, scale: f64) -> Level {
        Level {
            w,
            h,
            scale,
            px: Img::filled(w + 2, h + 2, &DESK).data,
        }
    }

    /// Where the page's pixel (x, y) starts in `px`.
    fn at(&self, x: usize, y: usize) -> usize {
        ((y + 1) * (self.w + 2) + x + 1) * 3
    }

    /// The next level down: each pixel the mean of the four it covers, rounded.
    fn halved(&self) -> Level {
        let mut half = Level::desk(self.w / 2, self.h / 2, self.scale / 2.0);
        for y in 0..half.h {
            for x in 0..half.w {
                let o = half.at(x, y);
                for k in 0..3 {
                    let s: u32 = [(0, 0), (1, 0), (0, 1), (1, 1)]
                        .iter()
                        .map(|&(dx, dy)| u32::from(self.px[self.at(2 * x + dx, 2 * y + dy) + k]))
                        .sum();
                    half.px[o + k] = ((s + 2) / 4) as u8;
                }
            }
        }
        half
    }

    /// Adds this level's picture as `part` of a lens samples it, times its weight, to `acc` (360 by 640 RGB): each
    /// screen pixel bilinear between the four pixels round the page point under its middle.
    fn sample(&self, part: &Part, acc: &mut [f32]) {
        let stride = (self.w + 2) * 3;
        for (sy, &(j, wy)) in part.rows.iter().enumerate() {
            let (r0, r1) = (&self.px[j * stride..], &self.px[(j + 1) * stride..]);
            let out = &mut acc[sy * W * 3..(sy + 1) * W * 3];
            for (o, &(i, wx)) in out.as_chunks_mut::<3>().0.iter_mut().zip(&part.cols) {
                for (k, v) in o.iter_mut().enumerate() {
                    *v += bilinear(r0, r1, i * 3 + k, wx, wy) * part.weight;
                }
            }
        }
    }

    /// Adds this level's colour at one screen pixel, which samples it at the column (`i`, `wx`) and the row (`j`, `wy`)
    /// ([`Level::axis`]), times `weight`, to `acc`: as [`Level::sample`] adds it.
    fn add_at(&self, (i, wx): (usize, f32), (j, wy): (usize, f32), weight: f32, acc: &mut [f32; 3]) {
        let stride = (self.w + 2) * 3;
        let (r0, r1) = (&self.px[j * stride..], &self.px[(j + 1) * stride..]);
        for (k, v) in acc.iter_mut().enumerate() {
            *v += bilinear(r0, r1, i * 3 + k, wx, wy) * weight;
        }
    }

    /// For each of `n` screen pixels along an axis whose middle looks at the page coordinate `c` at the zoom `z`: the
    /// pixel of this level (with the desk round it, of `len` page pixels) before the page point under its middle, and
    /// how far toward the next one the point lies. Past the page both are the desk.
    fn axis(&self, n: usize, c: f64, z: f64, len: usize) -> Vec<(usize, f32)> {
        let mid = n as f64 / 2.0;
        (0..n)
            .map(|s| {
                let page = c + (s as f64 + 0.5 - mid) / z;
                // the pixel coordinate with the desk round it: a pixel's middle is at its number + 0.5
                let u = page * self.scale + 0.5;
                let i = u.floor();
                if i < 0.0 {
                    (0, 0.0)
                } else if i > len as f64 {
                    (len, 1.0)
                } else {
                    (i as usize, (u - i) as f32)
                }
            })
            .collect()
    }
}

/// The channel at `i` of the rows `r0` and `r1` (RGB) mixed with the same channel of the pixel after it in each and
/// between the rows: `wx` of the way across, `wy` down.
fn bilinear(r0: &[u8], r1: &[u8], i: usize, wx: f32, wy: f32) -> f32 {
    let (a, b) = (f32::from(r0[i]), f32::from(r0[i + 3]));
    let (c, d) = (f32::from(r1[i]), f32::from(r1[i + 3]));
    let top = a + (b - a) * wx;
    let bottom = c + (d - c) * wx;
    top + (bottom - top) * wy
}

/// A picture being drawn: RGB, one `f32` a channel, at two pixels a page unit.
#[derive(Clone)]
struct Canvas {
    w: usize,
    h: usize,
    px: Vec<f32>,
}

impl Canvas {
    /// A canvas of `w` by `h` all `col`.
    fn new(w: usize, h: usize, col: [u8; 3]) -> Canvas {
        let px = (0..w * h).flat_map(|_| col.map(f32::from)).collect();
        Canvas { w, h, px }
    }

    /// Mixes `col` into the pixel (x, y) by `a` (0 to 1).
    fn mix(&mut self, x: usize, y: usize, col: [u8; 3], a: f32) {
        let i = (y * self.w + x) * 3;
        for (p, c) in self.px[i..i + 3].iter_mut().zip(col) {
            *p += (f32::from(c) - *p) * a;
        }
    }

    /// The pixels from `lo` to `hi` (page units) along an axis of `n` pixels: the first and one past the last that they
    /// touch, cut to the canvas.
    fn span(lo: f64, hi: f64, n: usize) -> (usize, usize) {
        let a = (lo * PX).floor().max(0.0);
        let b = (hi * PX).ceil().min(n as f64);
        if b <= a { (0, 0) } else { (a as usize, b as usize) }
    }

    /// The box from (`x0`, `y0`) to (`x1`, `y1`) (page units) in `col` at `a`, each pixel by how much of it the box
    /// covers.
    fn rect(&mut self, [x0, y0, x1, y1]: [f64; 4], col: [u8; 3], a: f32) {
        // how much of the pixel `i` the stretch from `lo` to `hi` (pixels) covers
        let share = |i: usize, lo: f64, hi: f64| (hi.min(i as f64 + 1.0) - lo.max(i as f64)).clamp(0.0, 1.0);
        let ((xa, xb), (ya, yb)) = (Canvas::span(x0, x1, self.w), Canvas::span(y0, y1, self.h));
        for y in ya..yb {
            let sy = share(y, y0 * PX, y1 * PX);
            for x in xa..xb {
                let cov = sy * share(x, x0 * PX, x1 * PX);
                if cov > 0.0 {
                    self.mix(x, y, col, a * cov as f32);
                }
            }
        }
    }

    /// A stroke through `pts` (page units, each with its half width) in `col` at `a`, round at its ends and joints:
    /// each pixel takes the most any piece covers of it, all of it within the half width of the piece's middle line
    /// and fading to none a pixel further out.
    fn stroke(&mut self, pts: &[[f64; 3]], col: [u8; 3], a: f32) {
        let Some(&[x, y, _]) = pts.first() else {
            return;
        };
        let (mut x0, mut y0, mut x1, mut y1) = (x, y, x, y);
        let reach = pts.iter().map(|p| p[2]).fold(0.0, f64::max) + 1.0 / PX;
        for p in pts {
            (x0, y0, x1, y1) = (x0.min(p[0]), y0.min(p[1]), x1.max(p[0]), y1.max(p[1]));
        }
        let ((xa, xb), (ya, yb)) = (
            Canvas::span(x0 - reach, x1 + reach, self.w),
            Canvas::span(y0 - reach, y1 + reach, self.h),
        );
        let bw = xb - xa;
        let mut cov = vec![0.0_f64; bw * (yb - ya)];
        let pieces: Vec<[[f64; 3]; 2]> = if pts.len() == 1 {
            vec![[pts[0], pts[0]]]
        } else {
            pts.windows(2).map(|w| [w[0], w[1]]).collect()
        };
        for [p, q] in pieces {
            // the piece in pixels
            let (px, py, pw) = (p[0] * PX, p[1] * PX, p[2] * PX);
            let (qx, qy, qw) = (q[0] * PX, q[1] * PX, q[2] * PX);
            let r = pw.max(qw) + 1.0;
            let (vx, vy) = (qx - px, qy - py);
            let long = vx * vx + vy * vy;
            let (ia, ib) = (
                ((px.min(qx) - r).floor().max(xa as f64)) as usize,
                ((px.max(qx) + r).ceil().min(xb as f64)) as usize,
            );
            let (ja, jb) = (
                ((py.min(qy) - r).floor().max(ya as f64)) as usize,
                ((py.max(qy) + r).ceil().min(yb as f64)) as usize,
            );
            for j in ja..jb {
                for i in ia..ib {
                    let (dx, dy) = (i as f64 + 0.5 - px, j as f64 + 0.5 - py);
                    let u = if long > 0.0 {
                        ((dx * vx + dy * vy) / long).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let (ex, ey) = (dx - u * vx, dy - u * vy);
                    let half = pw + (qw - pw) * u;
                    let c = (half + 0.5 - (ex * ex + ey * ey).sqrt()).clamp(0.0, 1.0);
                    let k = (j - ya) * bw + (i - xa);
                    cov[k] = cov[k].max(c);
                }
            }
        }
        for j in ya..yb {
            for i in xa..xb {
                let c = cov[(j - ya) * bw + (i - xa)];
                if c > 0.0 {
                    self.mix(i, j, col, a * c as f32);
                }
            }
        }
    }

    /// What `inside` holds (page units) within the box from (`x0`, `y0`) to (`x1`, `y1`), in `col` at `a`: each pixel
    /// by how much of it is inside ([`Canvas::coverage`]).
    fn shape(&mut self, bbox: [f64; 4], inside: impl Fn(f64, f64) -> bool, col: [u8; 3], a: f32) {
        let (w, h) = (self.w, self.h);
        Canvas::coverage(w, h, bbox, inside, |i, j, cov| self.mix(i, j, col, a * cov));
    }

    /// How much of each pixel of a canvas `w` by `h` that `inside` holds (page units) within the box from (`x0`, `y0`)
    /// to (`x1`, `y1`): `each(i, j, share)` for every pixel it holds any of, looked at in 16 points where the pixel's
    /// corners do not all agree.
    fn coverage(
        w: usize,
        h: usize,
        [x0, y0, x1, y1]: [f64; 4],
        inside: impl Fn(f64, f64) -> bool,
        mut each: impl FnMut(usize, usize, f32),
    ) {
        let ((xa, xb), (ya, yb)) = (Canvas::span(x0, x1, w), Canvas::span(y0, y1, h));
        if xb <= xa || yb <= ya {
            return;
        }
        // the pixels' corners: (xb - xa + 1) by (yb - ya + 1)
        let cw = xb - xa + 1;
        let corners: Vec<bool> = (ya..=yb)
            .flat_map(|j| (xa..=xb).map(move |i| (i, j)))
            .map(|(i, j)| inside(i as f64 / PX, j as f64 / PX))
            .collect();
        for j in ya..yb {
            for i in xa..xb {
                let k = (j - ya) * cw + (i - xa);
                let four = [corners[k], corners[k + 1], corners[k + cw], corners[k + cw + 1]];
                let cov = if four.iter().all(|&c| c == four[0]) {
                    if four[0] { 1.0 } else { 0.0 }
                } else {
                    let n = (0..16)
                        .filter(|s| {
                            let (sx, sy) = (f64::from(s % 4) + 0.5, f64::from(s / 4) + 0.5);
                            inside((i as f64 + sx / 4.0) / PX, (j as f64 + sy / 4.0) / PX)
                        })
                        .count();
                    n as f32 / 16.0
                };
                if cov > 0.0 {
                    each(i, j, cov);
                }
            }
        }
    }
}

/// The paper's fibre, from the match's seed: short strands, darker and lighter, and a few specks, all faint.
fn fibre(c: &mut Canvas, seed: u64) {
    let mut rng = Generator::from_seq(&[seed, 0x9A9E]);
    let (strands, specks) = FIBRES;
    for _ in 0..strands {
        let (x, y) = (rng.random() * PAGE_W, rng.random() * PAGE_H);
        let turn = rng.random() * dmath::PI;
        let long = 2.0 + 7.0 * rng.random();
        let half = 0.12 + 0.18 * rng.random();
        let tone = if rng.random() < 0.7 {
            FIBRE_TONES[0]
        } else {
            FIBRE_TONES[1]
        };
        let a = 0.10 + 0.20 * rng.random();
        let (dx, dy) = (dmath::cos(turn) * long / 2.0, dmath::sin(turn) * long / 2.0);
        c.stroke(&[[x - dx, y - dy, half], [x + dx, y + dy, half]], tone, a as f32);
    }
    for _ in 0..specks {
        let (x, y) = (rng.random() * PAGE_W, rng.random() * PAGE_H);
        let r = 0.2 + 0.4 * rng.random();
        let a = 0.15 + 0.20 * rng.random();
        c.stroke(&[[x, y, r]], FIBRE_TONES[2], a as f32);
    }
}

/// The five staff systems: their lines, their bar lines and ends, and a clef at each one's start.
fn staves(c: &mut Canvas) {
    let [left, right] = STAFF_X;
    for top in STAFF_TOPS {
        let bottom = top + 4.0 * LINE_GAP;
        for k in 0..5 {
            let y = top + f64::from(k) * LINE_GAP;
            let (w, a) = LINE;
            c.rect([left, y - w / 2.0, right, y + w / 2.0], INK, a);
        }
        let (w, a) = BAR_LINE;
        let bars = (1..).map(|k| f64::from(k) * BAR_EVERY).take_while(|&x| x < right);
        for x in [left, right].into_iter().chain(bars) {
            c.rect(
                [x - w / 2.0, top - LINE.0 / 2.0, x + w / 2.0, bottom + LINE.0 / 2.0],
                INK,
                a,
            );
        }
        clef(c, CLEF_X, top + 3.0 * LINE_GAP);
    }
}

/// Whether the page point (`x`, `y`) lies within `r` of a line the staves print: a staff's five lines, its bar lines
/// or its ends.
#[cfg(test)]
pub(crate) fn near_a_line(x: f64, y: f64, r: f64) -> bool {
    let [left, right] = STAFF_X;
    let bars: Vec<f64> = [left, right]
        .into_iter()
        .chain((1..).map(|k| f64::from(k) * BAR_EVERY).take_while(|&x| x < right))
        .collect();
    STAFF_TOPS.iter().any(|&top| {
        let bottom = top + 4.0 * LINE_GAP;
        let across = (left - r..=right + r).contains(&x);
        let on_line = (0..5).any(|k| (y - (top + f64::from(k) * LINE_GAP)).abs() <= r);
        let on_bar = (top - r..=bottom + r).contains(&y) && bars.iter().any(|b| (x - b).abs() <= r);
        (across && on_line) || on_bar
    })
}

/// A treble clef with its stem at `x` and its spiral on the G line at `y` (page units).
fn clef(c: &mut Canvas, x: f64, y: f64) {
    let at = |p: [f64; 3]| [x + p[0] * LINE_GAP, y + p[1] * LINE_GAP, p[2] * LINE_GAP];
    c.stroke(
        &smooth(&CLEF, 16).into_iter().map(at).collect::<Vec<_>>(),
        INK,
        CLEF_INK,
    );
    let [bx, by, _] = CLEF[0];
    c.stroke(&[at([bx, by, CLEF_BLOB])], INK, CLEF_INK);
}

/// A smooth way through the points `p` (x, y and a half width): a Catmull-Rom spline, `n` points between each two.
fn smooth(p: &[[f64; 3]], n: u32) -> Vec<[f64; 3]> {
    let at = |i: isize| p[i.clamp(0, p.len() as isize - 1) as usize];
    let mut out = Vec::with_capacity(p.len() * n as usize + 1);
    for i in 0..p.len().saturating_sub(1) as isize {
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 0..n {
            let t = f64::from(k) / f64::from(n);
            let (t2, t3) = (t * t, t * t * t);
            out.push(std::array::from_fn(|d| {
                0.5 * (2.0 * p1[d]
                    + (p2[d] - p0[d]) * t
                    + (2.0 * p0[d] - 5.0 * p1[d] + 4.0 * p2[d] - p3[d]) * t2
                    + (3.0 * p1[d] - p0[d] - 3.0 * p2[d] + p3[d]) * t3)
            }));
        }
    }
    out.extend(p.last());
    out
}

/// How far a piece of cover reaches from its anchor, whatever its turn: a unit past its outline's reach in
/// `bf_barfight::page` (27 its size for a note head, 75 for a big note).
pub(crate) fn reach(piece: &CoverPiece) -> f64 {
    let at_one = match piece.kind {
        PieceKind::NoteHead => 28.0,
        PieceKind::BigNote => 76.0,
    };
    at_one * piece.s.abs()
}

/// The box round a piece of cover (page units): its left, top, right and bottom.
fn bbox(piece: &CoverPiece) -> [f64; 4] {
    let r = reach(piece);
    [piece.x - r, piece.y - r, piece.x + r, piece.y + r]
}

/// A piece of cover printed in ink: every point its shape holds.
fn print(c: &mut Canvas, piece: &CoverPiece) {
    c.shape(bbox(piece), |x, y| piece.contains(x, y), INK, 1.0);
}

/// The cover's ink taken away from the page `c` as printed under it: every pixel the cover holds greyed toward the ink
/// as far as the smudge's blotches say there, by how much of the pixel the cover holds (the most any piece holds,
/// where pieces overlap).
fn smudge(c: &mut Canvas, cover: &[CoverPiece], blotches: &Blotches) {
    let (w, h) = (c.w, c.h);
    let mut held = vec![0.0_f32; w * h];
    for piece in cover {
        Canvas::coverage(
            w,
            h,
            bbox(piece),
            |x, y| piece.contains(x, y),
            |i, j, cov| {
                let k = j * w + i;
                held[k] = held[k].max(cov);
            },
        );
    }
    for (k, &cov) in held.iter().enumerate().filter(|&(_, &cov)| cov > 0.0) {
        let (i, j) = (k % w, k / w);
        let grey = blotches.smudge((i as f64 + 0.5) / PX, (j as f64 + 0.5) / PX);
        c.mix(i, j, INK, cov * grey as f32);
    }
}
