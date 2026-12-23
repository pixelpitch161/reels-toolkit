//! What the parts of the BASS OBOE's look share: the screen's floor axes, points on the screen, colour ramps.

use std::cell::RefCell;

use bf_picture::camera::{Cam, V3};
use bf_picture::config::{BAYER, H, W};
use bf_picture::img::Img;
use bf_picture::np;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::to_world;

/// A point on the screen, in the small picture's pixels.
pub(super) type P2 = (f64, f64);

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// A point (or a way) of the ring in the screen's floor axes: X across to the right, Z down toward the camera.
pub(super) fn xz(p: [f64; 2]) -> [f64; 2] {
    [(p[0] - p[1]) * S2, (p[0] + p[1]) * S2]
}

/// The ring's point (or way) at `x` across and `z` down the screen.
pub(super) fn ring(x: f64, z: f64) -> [f64; 2] {
    [(x + z) * S2, (z - x) * S2]
}

/// The point `x` across, `z` down the screen and `y` high, on the screen, and how deep it is.
pub(super) fn px(cam: &Cam, x: f64, z: f64, y: f64) -> (P2, f64) {
    let r = ring(x, z);
    let w = [to_world(r[0], r[1], y)];
    (cam.wp(&w)[0], cam.depth(&w)[0])
}

/// `ramp` at `v` (0 its first colour, 1 its last), in flat steps, dithered by the pixel's own threshold `soft` of a
/// step (0 none).
pub(super) fn ramp(ramp: &[V3], v: f64, x: usize, y: usize, soft: f64) -> V3 {
    let n = ramp.len();
    let b = (BAYER[y % 4][x % 4] - 0.5) * soft;
    let i = (v.clamp(0.0, 1.0) * n as f64 + b).floor().clamp(0.0, (n - 1) as f64);
    ramp[i as usize]
}

pub(super) fn mix(a: V3, b: V3, s: f64) -> V3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * s)
}

/// 0 below `a`, 1 above `b`, smooth between.
pub(super) fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// A box on the frame: its first column and row, and the ones past its last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Win {
    pub x: [usize; 2],
    pub y: [usize; 2],
}

impl Win {
    /// All of the frame.
    pub const ALL: Win = Win { x: [0, W], y: [0, H] };

    /// The one round `pts` and `pad` pixels more on every side, cut at the frame's edge.
    pub fn round(pts: impl IntoIterator<Item = P2>, pad: f64) -> Win {
        let far = f64::INFINITY;
        let b = pts.into_iter().fold([far, far, -far, -far], |b, p| {
            [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]
        });
        let cut = |v: f64, n: usize| v.clamp(0.0, n as f64) as usize;
        Win {
            x: [cut((b[0] - pad).floor(), W), cut((b[2] + pad).ceil() + 1.0, W)],
            y: [cut((b[1] - pad).floor(), H), cut((b[3] + pad).ceil() + 1.0, H)],
        }
    }

    pub fn wide(self) -> usize {
        self.x[1].saturating_sub(self.x[0])
    }

    pub fn high(self) -> usize {
        self.y[1].saturating_sub(self.y[0])
    }

    /// Its pixels, row by row.
    pub fn cells(self) -> impl Iterator<Item = (usize, usize)> {
        let [xa, xb] = self.x;
        (self.y[0]..self.y[1]).flat_map(move |y| (xa..xb).map(move |x| (x, y)))
    }

    /// The samples of its rows in a picture as big as the frame.
    fn rows(self) -> impl Iterator<Item = std::ops::Range<usize>> {
        let [xa, xb] = self.x;
        (self.y[0]..self.y[1])
            .filter(move |_| xa < xb)
            .map(move |y| (y * W + xa) * 3..(y * W + xb) * 3)
    }
}

thread_local! {
    /// Pictures as big as the frame, to draw on; what is in them is anything.
    static SHEETS: RefCell<Vec<Img<f32>>> = const { RefCell::new(Vec::new()) };
}

/// Hands `work` a picture as big as the frame that holds anything.
fn on_sheet<R>(work: impl FnOnce(&mut Img<f32>) -> R) -> R {
    let mut sheet = SHEETS.with_borrow_mut(Vec::pop).unwrap_or_else(|| Img::new(W, H, 3));
    let out = work(&mut sheet);
    SHEETS.with_borrow_mut(|all| all.push(sheet));
    out
}

/// Lets `draw` draw on the frame as on a picture of floats. It sees and changes nothing but what is in `win`: to copy
/// all of the frame there and back takes longer than what is drawn.
pub(super) fn within(fr: &mut Frame, win: Win, draw: impl FnOnce(&mut Img<f32>)) {
    on_sheet(|arr| {
        for r in win.rows() {
            for (to, from) in arr.data[r.clone()].iter_mut().zip(&fr.pil.data[r]) {
                *to = f32::from(*from);
            }
        }
        draw(arr);
        for r in win.rows() {
            for (to, from) in fr.pil.data[r.clone()].iter_mut().zip(&arr.data[r]) {
                *to = np::clip_u8_f32(*from);
            }
        }
    });
}

/// What `draw` puts on the picture in `win`, shrunk to `s` of its size about `c`.
pub(super) fn grown(arr: &mut Img<f32>, win: Win, c: P2, s: f64, draw: impl FnOnce(&mut Img<f32>)) {
    if s >= 0.999 {
        draw(arr);
        return;
    }
    // where the pixel at `v` is taken from, and all that takes from between `a` and `b`
    let from = |v: usize, c: f64| (c + (v as f64 - c) / s).round();
    let to = |[a, b]: [usize; 2], c: f64| {
        let at = |v: usize| (c + (v as f64 - c) * s).max(0.0);
        ((at(a) - 1.0).max(0.0) as usize, (at(b) + 2.0) as usize)
    };
    on_sheet(|was| {
        on_sheet(|big| {
            for r in win.rows() {
                was.data[r.clone()].copy_from_slice(&arr.data[r.clone()]);
                big.data[r.clone()].copy_from_slice(&arr.data[r]);
            }
            draw(big);
            let ((xa, xb), (ya, yb)) = (to(win.x, c.0), to(win.y, c.1));
            let has = |v: f64, w: [usize; 2]| v >= w[0] as f64 && v < w[1] as f64;
            for y in ya..yb.min(H) {
                for x in xa..xb.min(W) {
                    let (fx, fy) = (from(x, c.0), from(y, c.1));
                    if !has(fx, win.x) || !has(fy, win.y) {
                        continue;
                    }
                    let at = was.at(fx as usize, fy as usize);
                    if big.data[at..at + 3] != was.data[at..at + 3] {
                        let to = arr.at(x, y);
                        arr.data[to..to + 3].copy_from_slice(&big.data[at..at + 3]);
                    }
                }
            }
        });
    });
}

/// What is looked up instead of worked out for every pixel: something at every `step` of a unit both ways.
pub(super) struct Sheet<T> {
    lo: [f64; 2],
    n: [usize; 2],
    fine: f64,
    cells: Vec<T>,
}

impl<T: Copy> Sheet<T> {
    /// It covers from `lo` to `hi`; `cell` says what is at a place.
    pub fn new(lo: [f64; 2], hi: [f64; 2], step: f64, cell: impl Fn([f64; 2]) -> T) -> Sheet<T> {
        let n = [0, 1].map(|i| ((hi[i] - lo[i]) / step) as usize + 1);
        let at = |k: usize| [lo[0] + (k % n[0]) as f64 * step, lo[1] + (k / n[0]) as f64 * step];
        Sheet {
            lo,
            n,
            fine: 1.0 / step,
            cells: (0..n[0] * n[1]).map(|k| cell(at(k))).collect(),
        }
    }

    /// What is nearest to a place, if it covers it.
    pub fn at(&self, q: [f64; 2]) -> Option<T> {
        let [a, b] = [0, 1].map(|i| (q[i] - self.lo[i]) * self.fine + 0.5);
        let [w, h] = self.n;
        (a >= 0.0 && b >= 0.0 && a < w as f64 && b < h as f64).then(|| self.cells[b as usize * w + a as usize])
    }
}

/// How long what the clock and the years left on the picture takes to go when a special starts.
const GOES: f64 = 0.06;
/// How long the dial takes to come back after it.
const BACK: f64 = 0.4;

/// When its specials have the ring: from when (a windup included) to when. What the clock and the years left on the
/// picture, words and marks in the canvas, makes room for them.
#[derive(Clone, Debug, Default)]
pub(super) struct Specials(Vec<[f64; 2]>);

impl Specials {
    pub fn read(p: &PictureCtx, k: usize) -> Specials {
        let mut all: Vec<[f64; 2]> = Vec::new();
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            match e.kind.as_str() {
                "bow_wind" | "bow_start" | "bor_start" | "bog_start" => {
                    // (a windup and the blow after it are one)
                    if all.last().is_none_or(|s| s[1] <= e.t) {
                        all.push([e.t, f64::INFINITY]);
                    }
                }
                "bow_end" | "bor_end" | "bog_end" => {
                    if let Some(s) = all.last_mut() {
                        s[1] = s[1].min(e.t);
                    }
                }
                _ => {}
            }
        }
        Specials(all)
    }

    /// How much is left at `t` of something that came at `t0`: a special that starts on that very step or later takes it
    /// away.
    pub fn leave(&self, t0: f64, t: f64) -> f64 {
        let next = self.0.iter().map(|s| s[0]).find(|&s| s >= t0 - 1e-6);
        next.map_or(1.0, |s| 1.0 - ss(0.0, GOES, t - s))
    }

    /// How much of the dial is there at `t`: none of it while a special has the ring.
    pub fn clear(&self, t: f64) -> f64 {
        let now = self.0.iter().rev().find(|s| s[0] <= t);
        now.map_or(1.0, |s| {
            if t < s[1] {
                1.0 - ss(0.0, GOES, t - s[0])
            } else {
                ss(0.0, BACK, t - s[1])
            }
        })
    }
}
