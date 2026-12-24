//! The page as printed (design 5.2, one look: paper and ink): old paper with a faint fibre drawn from the match's seed,
//! browner toward its edges, four staff systems across it (lines 9 apart) with bar lines every 124 and a treble clef at
//! each system's start, a tune printed small on them wherever neither a ball nor a piece of cover stands, and the cover
//! in ink, each piece the exact shape the engine's cover has ([`CoverPiece::contains`]). What lies round the page is
//! the place's ([`super::place`]); a page alone has the desk's plain colour there ([`DESK`]).
//!
//! The page is drawn once, at two pixels a unit (1440 by 784), smoothed at every edge, and kept with its halvings down
//! to 180 by 98 (a mip pyramid). A frame samples it through the camera from the two halvings nearest its zoom,
//! bilinear in each and mixed between them (trilinear), so the thin staff lines neither shimmer nor pop as the camera
//! glides. At zoom 0.5 a frame is the 360 by 196 halving itself, pixel for pixel.
//!
//! A video's page is printed bare, with no cover: the paper with its fibre and its staves, on which its frames stand the
//! cover in relief ([`super::relief`]), and what a bite scorches where it reached the paper ([`Paper::at`],
//! [`super::bites`]). The page with its cover printed on it is the desk's Page row's ([`super::preview`]).

use bf_barfight::page::{CoverPiece, PAGE_H, PAGE_W, PieceKind};
use bf_core::dmath;
use bf_core::rng::Generator;

use super::lit::vnoise;
use crate::config::{H, W, lerp, ss};
use crate::img::{Img, Rgb8};

/// The paper: old, so that the lamp's light on it is warm and never white.
pub const PAPER: [u8; 3] = [236, 214, 176];
/// The ink of the cover.
pub const INK: [u8; 3] = [30, 26, 38];
/// The ink of what is printed on the page: the staves, the clefs and the tune.
const PRINT: [u8; 3] = [64, 36, 58];
/// The desk round the page.
pub const DESK: [u8; 3] = [34, 30, 44];

/// Pixels a page unit at the pyramid's base.
const PX: f64 = 2.0;
/// The halvings kept below the base: 720 by 392, 360 by 196 (zoom 0.5) and 180 by 98.
const HALVINGS: usize = 3;
/// The staff systems' top lines, down the page.
const STAFF_TOPS: [f64; 4] = [38.0, 130.0, 222.0, 314.0];
/// How far apart a staff's five lines are.
const LINE_GAP: f64 = 9.0;
/// Where the staves start and end across the page.
const STAFF_X: [f64; 2] = [112.0, 608.0];
/// How far apart the bar lines are, counted from where the staves start.
const BAR_EVERY: f64 = 124.0;
/// A staff line's width, and its ink's strength.
const LINE: (f64, f32) = (1.0, 0.46);
/// A bar line's width (the system's ends' too), and its ink's strength.
const BAR_LINE: (f64, f32) = (1.2, 0.50);
/// The clefs' ink's strength.
const CLEF_INK: f32 = 0.80;
/// Where a clef's stem stands, across the page.
const CLEF_X: f64 = 125.0;
/// The fibre: how many strands and specks the page has.
const FIBRES: (u32, u32) = (2600, 700);
/// The fibre's darker and lighter strands, and the specks.
const FIBRE_TONES: [[u8; 3]; 3] = [[198, 170, 128], [248, 232, 202], [184, 150, 108]];
/// How the paper has aged: how much lighter and darker its grain and its slow clouds make it; the brown its edge has
/// gone, how strongly, and how far in it reaches at the least and how much farther in places (page units).
const GRAIN: (f32, f32) = (0.10, 0.10);
const OLD_EDGE: ([f32; 3], f32, f64, f64) = ([176.0, 122.0, 78.0], 0.42, 17.0, 9.0);
/// The sides' colours on the page: how strong each lies where it is thin and where it is deep, and how much more along its
/// shore.
const WASH: (f64, f64, f64) = (0.28, 0.50, 0.30);
/// How wide the bare margin round the page is, and how far the colour runs over it or stays behind (page units).
const MARGIN: (f64, f64) = (9.5, 2.6);
/// The colours' shores: how far they lie off the page's middle, and how far they run out from there, in wide bays and in
/// small ones (page units).
const SHORE: (f64, f64, f64) = (13.0, 9.0, 3.5);
/// The tune: its ink's strength, a note's head (half as wide and half as tall), the width of its stem and how long that
/// is, and how thick a beam is.
const TUNE_INK: f32 = 0.34;
const HEAD: (f64, f64) = (5.2, 3.6);
const STEM: (f64, f64) = (1.2, 27.0);
const BEAM: f64 = 3.4;
/// How far a ball keeps the tune off its middle, and a piece of cover off its reach.
const CLEAR: (f64, f64) = (48.0, 4.0);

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

/// The printed page: its pyramid.
pub(crate) struct Paper {
    /// The page at two pixels a unit, then each halving: 1440 by 784 down to 180 by 98.
    levels: Vec<Level>,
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
    /// The page of a match with the seed `seed`, its balls standing at `balls` and the pieces of `cover` on it: printed
    /// with them where `printed`, else bare; and its halvings. The tune keeps clear of both.
    pub(crate) fn new(
        seed: u64,
        cover: &[CoverPiece],
        balls: &[(f64, f64)],
        printed: bool,
        sides: Option<[[u8; 3]; 2]>,
    ) -> Paper {
        let mut c = Canvas::new((PAGE_W * PX) as usize, (PAGE_H * PX) as usize, PAPER);
        fibre(&mut c, seed);
        aged(&mut c);
        if let Some(sides) = sides {
            washed(&mut c, seed, sides);
        }
        let clear: Vec<(f64, f64, f64)> = (balls.iter().map(|&(x, y)| (x, y, CLEAR.0)))
            .chain(cover.iter().map(|k| (k.x, k.y, reach(k) + CLEAR.1)))
            .collect();
        tune(&mut c, seed, &clear);
        staves(&mut c);
        for piece in cover.iter().filter(|_| printed) {
            print(&mut c, piece);
        }
        let mut levels = vec![Level::of(&c)];
        for k in 0..HALVINGS {
            let half = levels[k].halved();
            levels.push(half);
        }
        Paper { levels }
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
        let Some(lens) = self.lens(view) else {
            return Img::filled(W, H, &DESK);
        };
        let mut acc = vec![0.0_f32; W * H * 3];
        for part in &lens.parts {
            self.levels[part.level].sample(part, &mut acc);
        }
        let px = acc.iter().map(|&v| (v + 0.5).clamp(0.0, 255.0) as u8).collect();
        Img::from_vec(W, H, 3, px)
    }

    /// The page at the screen pixel (`x`, `y`) seen through `lens`, as [`Paper::view`] samples it there.
    pub(crate) fn at(&self, lens: &Lens, x: usize, y: usize) -> [f32; 3] {
        let mut page = [0.0_f32; 3];
        for part in &lens.parts {
            self.levels[part.level].add_at(part.cols[x], part.rows[y], part.weight, &mut page);
        }
        page
    }
}

impl Level {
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

/// Ages the paper: a fine grain and slow clouds in it, and its edge gone brown.
fn aged(c: &mut Canvas) {
    // the grain is so fine that a tile of it, mirrored, does for the whole page; the clouds are as wide as a hand, so
    // one value does for a block of pixels
    const TILE: usize = 256;
    const BLOCK: usize = 8;
    let grain: Vec<f32> = (0..TILE * TILE)
        .map(|i| {
            let (x, y) = ((i % TILE) as f64, (i / TILE) as f64);
            (0.55 * vnoise(x * 0.35, y * 0.35, 2) + 0.45 * vnoise(x * 0.9, y * 0.9, 4)) as f32
        })
        .collect();
    let fold = |v: usize| {
        let at = v % (2 * TILE);
        at.min(2 * TILE - 1 - at)
    };
    let blocks = c.w.div_ceil(BLOCK);
    let clouds: Vec<f32> = (0..blocks * c.h.div_ceil(BLOCK))
        .map(|i| vnoise((i % blocks) as f64 * 0.080, (i / blocks) as f64 * 0.096, 8) as f32)
        .collect();
    let (brown, strong, near, far) = OLD_EDGE;
    let (fine, slow) = GRAIN;
    for y in 0..c.h {
        let v = (y as f64 + 0.5) / PX;
        for x in 0..c.w {
            let u = (x as f64 + 0.5) / PX;
            let k = (1.0 - 0.6 * fine + fine * grain[fold(y) * TILE + fold(x)])
                * (1.0 - slow * (clouds[y / BLOCK * blocks + x / BLOCK] - 0.4));
            let edge = u.min(PAGE_W - u).min(v.min(PAGE_H - v));
            let old = if edge < near + far {
                strong * (1.0 - ss(0.0, near + far * vnoise(u * 0.06, v * 0.06, 6), edge)) as f32
            } else {
                0.0
            };
            let i = (y * c.w + x) * 3;
            for (p, b) in c.px[i..i + 3].iter_mut().zip(brown) {
                *p *= k;
                *p += (b - *p) * old;
            }
        }
    }
}

/// Washes each half of the page in its side's colour, thin as water colour: up to a ragged shore on either side of the
/// page's middle, where a strip of bare paper stays between them; the colour lies in clouds and has gathered along its shore.
fn washed(c: &mut Canvas, seed: u64, sides: [[u8; 3]; 2]) {
    const BLOCK: usize = 4;
    let tints = sides.map(|col| {
        let col = super::lit::lifted(col.map(f64::from));
        let top = col[0].max(col[1]).max(col[2]).max(1.0);
        // (its hue, light: a dark side's colour washes as light as a light one's)
        col.map(|v| lerp(v, v / top * 255.0, 0.7) / 255.0)
    });
    let shore = |v: f64, s: u64| {
        let at = |k: f64, w: u64| 2.0 * vnoise(v * k, 0.5, seed ^ (s * 77 + w)) - 1.0;
        SHORE.0 + SHORE.1 * at(0.013, 1) + SHORE.2 * at(0.07, 2) + 1.4 * at(0.42, 3)
    };
    let blocks = c.w.div_ceil(BLOCK);
    let clouds: Vec<f64> = (0..blocks * c.h.div_ceil(BLOCK))
        .map(|i| {
            let (x, y) = ((i % blocks) as f64, (i / blocks) as f64);
            0.65 * vnoise(x * 0.036, y * 0.036, seed ^ 91) + 0.35 * vnoise(x * 0.15, y * 0.15, seed ^ 92)
        })
        .collect();
    let (thin, deep, rim) = WASH;
    for y in 0..c.h {
        let v = (y as f64 + 0.5) / PX;
        let shores = [shore(v, 0), shore(v, 1)];
        for x in 0..c.w {
            let u = (x as f64 + 0.5) / PX;
            let s = usize::from(u > PAGE_W / 2.0);
            let edge = u.min(PAGE_W - u).min(v.min(PAGE_H - v));
            // (round the page a margin stays bare)
            let margin = if edge < 2.0 * MARGIN.0 {
                MARGIN.0 + MARGIN.1 * (2.0 * vnoise((u + v) * 0.09, (u - v) * 0.09, seed ^ 93) - 1.0)
            } else {
                MARGIN.0
            };
            let off = ((u - PAGE_W / 2.0).abs() - shores[s]).min(edge - margin);
            if off <= 0.0 {
                continue;
            }
            let cloud = clouds[y / BLOCK * blocks + x / BLOCK];
            let k = lerp(thin, deep, ss(0.30, 0.72, cloud)) + rim * dmath::exp(-off / 2.2);
            let k = (k * (off * PX).min(1.0)) as f32;
            let i = (y * c.w + x) * 3;
            for (p, t) in c.px[i..i + 3].iter_mut().zip(tints[s]) {
                *p *= 1.0 - k + k * t as f32;
            }
        }
    }
}

/// The tune, from the match's seed: groups of one, two or four small notes along every bar of the staves, left out where
/// one of the discs of `clear` (each its middle and its radius) stands.
fn tune(c: &mut Canvas, seed: u64, clear: &[(f64, f64, f64)]) {
    let mut rng = Generator::from_seq(&[seed, 0x7E5E]);
    let (w, h) = (c.w, c.h);
    let mut ink = vec![0.0_f32; w * h];
    let mut put = |bbox: [f64; 4], inside: &dyn Fn(f64, f64) -> bool| {
        Canvas::coverage(w, h, bbox, inside, |i, j, share| {
            let v = &mut ink[j * w + i];
            *v = v.max(share);
        });
    };
    let stands = |x: f64, y: f64| {
        clear
            .iter()
            .any(|&(cx, cy, r)| (x - cx) * (x - cx) + (y - cy) * (y - cy) < r * r)
    };
    let within = |b: [f64; 4], x: f64, y: f64| x >= b[0] && x <= b[2] && y >= b[1] && y <= b[3];
    let bars = ((STAFF_X[1] - STAFF_X[0]) / BAR_EVERY).round() as u32;
    for top in STAFF_TOPS {
        let foot = top + 4.0 * LINE_GAP;
        for bar in 0..bars {
            let from = STAFF_X[0] + f64::from(bar) * BAR_EVERY;
            // the first bar starts after its clef
            let mut x = from + if bar == 0 { 33.0 } else { 11.0 };
            let end = from + BAR_EVERY - 11.0;
            while x < end {
                let n = [1_u32, 2, 4, 4, 2][((rng.random() * 5.0) as usize).min(4)];
                let apart = if n == 4 {
                    13.0 + 4.0 * rng.random()
                } else {
                    18.0 + 9.0 * rng.random()
                };
                let line = (rng.random() * 8.0).floor();
                let climb = (rng.random() * 5.0).floor() - 2.0;
                let (flag, rest) = (rng.random() < 0.5, 6.0 + 9.0 * rng.random());
                if x + apart * f64::from(n - 1) > end {
                    break;
                }
                let heads: Vec<(f64, f64)> = (0..n)
                    .map(|k| {
                        let on = (line + f64::from(k) * climb).clamp(-1.0, 9.0);
                        (x + f64::from(k) * apart, foot - 0.5 * LINE_GAP * on)
                    })
                    .collect();
                let on = x;
                x += apart * f64::from(n) + rest;
                if heads
                    .iter()
                    .any(|&(hx, hy)| [-20.0, 0.0, 20.0].iter().any(|d| stands(hx, hy + d)))
                {
                    continue;
                }
                let mean = heads.iter().map(|p| p.1).sum::<f64>() / f64::from(n);
                let up = mean > top + 2.0 * LINE_GAP;
                let ends = heads.iter().map(|p| p.1);
                let tip = if up {
                    ends.fold(f64::MAX, f64::min) - STEM.1
                } else {
                    ends.fold(f64::MIN, f64::max) + STEM.1
                };
                let side = if up { 4.5 } else { -4.5 };
                for &(hx, hy) in &heads {
                    put([hx - 7.0, hy - 7.0, hx + 7.0, hy + 7.0], &|px, py| {
                        let (dx, dy) = (px - hx, py - hy);
                        let (u, v) = (0.94 * dx + 0.34 * dy, 0.94 * dy - 0.34 * dx);
                        (u / HEAD.0) * (u / HEAD.0) + (v / HEAD.1) * (v / HEAD.1) <= 1.0
                    });
                    let sx = hx + side;
                    let stem = [sx - 0.5 * STEM.0, hy.min(tip), sx + 0.5 * STEM.0, hy.max(tip)];
                    put(stem, &|px, py| within(stem, px, py));
                }
                let last = on + apart * f64::from(n - 1);
                if n >= 2 {
                    for beam in 0..n / 2 {
                        let y = tip + f64::from(beam) * if up { 6.0 } else { -6.0 };
                        let beam = [on + side, y - 0.5 * BEAM, last + side, y + 0.5 * BEAM];
                        put(beam, &|px, py| within(beam, px, py));
                    }
                } else if flag {
                    let (sx, fall) = (on + side, if up { 13.0 } else { -13.0 });
                    put(
                        [sx - 1.0, tip.min(tip + fall) - 1.0, sx + 9.0, tip.max(tip + fall) + 1.0],
                        &|px, py| {
                            let u = ((px - sx) / 8.0).clamp(0.0, 1.0);
                            (py - tip - u * fall).abs() < 1.8 && px >= sx && px <= sx + 8.0
                        },
                    );
                }
            }
        }
    }
    for (i, &share) in ink.iter().enumerate().filter(|(_, share)| **share > 0.0) {
        c.mix(i % w, i / w, PRINT, TUNE_INK * share);
    }
}

/// The page's torn edge at the page point (`x`, `y`): how far inside its outline the point lies, and how far inside the
/// line where the tear has left the printed face and only the paper's light fibres show, both page units (below 0
/// outside). The sheet was torn out of its book all round: the outline runs a little out of the page's rectangle, the face
/// a little into it.
pub(crate) fn torn(x: f64, y: f64) -> (f64, f64) {
    let (left, right, top, foot) = (x, PAGE_W - x, y, PAGE_H - y);
    let edge = left.min(right).min(top.min(foot));
    if !(-TORN.0..TORN.1).contains(&edge) {
        return (edge, edge);
    }
    // along which edge, and where on it
    let (s, side) = if edge == top {
        (x, 21)
    } else if edge == foot {
        (x, 22)
    } else if edge == left {
        (y, 23)
    } else {
        (y, 24)
    };
    let at = |k: f64, w: u64| vnoise(s * k, 0.5, side * 16 + w);
    let out = 0.6 + 3.4 * at(0.035, 1) + 2.0 * at(0.17, 2) + 1.0 * at(0.75, 3);
    let face = 0.8 + 1.8 * at(0.05, 4) + 2.6 * at(0.21, 5) * at(0.09, 6) + 0.9 * at(0.9, 7);
    (edge + out, edge - face)
}

/// How far out of the page's rectangle its torn edge can run, and how far into it.
const TORN: (f64, f64) = (7.5, 6.5);

/// The staves' middle lines, down the page.
pub(super) fn middle_lines() -> [f64; 4] {
    STAFF_TOPS.map(|top| top + 2.0 * LINE_GAP)
}

/// The four staff systems: their lines, their bar lines and ends, and a clef at each one's start.
fn staves(c: &mut Canvas) {
    let [left, right] = STAFF_X;
    for top in STAFF_TOPS {
        let bottom = top + 4.0 * LINE_GAP;
        for k in 0..5 {
            let y = top + f64::from(k) * LINE_GAP;
            let (w, a) = LINE;
            c.rect([left, y - w / 2.0, right, y + w / 2.0], PRINT, a);
        }
        let (w, a) = BAR_LINE;
        let bars = (1..)
            .map(|k| left + f64::from(k) * BAR_EVERY)
            .take_while(|&x| x < right - 1.0);
        for x in [left, right].into_iter().chain(bars) {
            c.rect(
                [x - w / 2.0, top - LINE.0 / 2.0, x + w / 2.0, bottom + LINE.0 / 2.0],
                PRINT,
                a,
            );
        }
        clef(c, CLEF_X, top + 3.0 * LINE_GAP);
    }
}

/// A treble clef's strokes as points close together, in staff spaces from the G line at its stem ([`CLEF`]), each with
/// its half width: the last is the blob at its tail's end.
pub(super) fn clef_strokes() -> Vec<[f64; 3]> {
    let mut strokes = smooth(&CLEF, 16);
    let [bx, by, _] = CLEF[0];
    strokes.push([bx, by, CLEF_BLOB]);
    strokes
}

/// A treble clef with its stem at `x` and its spiral on the G line at `y` (page units).
fn clef(c: &mut Canvas, x: f64, y: f64) {
    let at = |p: [f64; 3]| [x + p[0] * LINE_GAP, y + p[1] * LINE_GAP, p[2] * LINE_GAP];
    c.stroke(
        &smooth(&CLEF, 16).into_iter().map(at).collect::<Vec<_>>(),
        PRINT,
        CLEF_INK,
    );
    let [bx, by, _] = CLEF[0];
    c.stroke(&[at([bx, by, CLEF_BLOB])], PRINT, CLEF_INK);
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
