//! The paint: its colours, and everything of it that lies on the floor ([`Floor`]). A stroke is a [`Daub`]: a patch of the
//! floor's own fine grid, every cell of it with the moment it is painted, so a stroke grows out from under whoever paints
//! it. It is wet at first (an ink edge, a light along its upper side, its own dark along its lower one), then dry (the tracks
//! of the bristles), then old (soaked in halfway to the floor), and the oldest shrink to nothing. When the Trombone wins all
//! of them come back, in the order they were made.

use bf_core::dmath::{self, TAU};
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene;

use super::kit::{W2, mix, rnd, ss};

pub(super) const INK: V3 = [10.0, 6.0, 18.0];
/// The line round what is dark on a dark floor.
const PALE: V3 = [250.0, 246.0, 255.0];

/// A paint: its name, wet, dry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Paint {
    pub(super) name: &'static str,
    pub(super) wet: V3,
    pub(super) dry: V3,
}

const fn paint(name: &'static str, wet: V3, dry: V3) -> Paint {
    Paint { name, wet, dry }
}

const PINK: Paint = paint("PINK", [255.0, 64.0, 150.0], [212.0, 52.0, 130.0]);
const SKY: Paint = paint("BLUE", [20.0, 190.0, 255.0], [24.0, 146.0, 206.0]);
const YELLOW: Paint = paint("YELLOW", [250.0, 190.0, 30.0], [228.0, 164.0, 50.0]);
const PURPLE: Paint = paint("PURPLE", [130.0, 60.0, 220.0], [100.0, 46.0, 170.0]);
const ORANGE: Paint = paint("ORANGE", [255.0, 128.0, 36.0], [222.0, 98.0, 40.0]);
const WHITE: Paint = paint("WHITE", [250.0, 248.0, 240.0], [214.0, 210.0, 214.0]);
const BLACK: Paint = paint("BLACK", [44.0, 32.0, 62.0], [44.0, 32.0, 62.0]);

/// Its paints in one fight: the three it goes round in, the face's blue, the black.
#[derive(Clone, Copy, Debug)]
pub(super) struct Palette {
    pub(super) of: [Paint; 5],
    /// The line round wet paint.
    pub(super) edge: V3,
}

impl Default for Palette {
    fn default() -> Palette {
        Palette {
            of: [PINK, SKY, YELLOW, SKY, BLACK],
            edge: INK,
        }
    }
}

/// A colour as the eye has it (CIE Lab).
fn lab(c: V3) -> V3 {
    let l = c.map(|v| {
        let v = v / 255.0;
        if v > 0.040_45 {
            dmath::pow((v + 0.055) / 1.055, 2.4)
        } else {
            v / 12.92
        }
    });
    let f = |v: f64| {
        if v > 0.008_856 {
            dmath::pow(v, 1.0 / 3.0)
        } else {
            7.787 * v + 16.0 / 116.0
        }
    };
    let x = f((0.4124 * l[0] + 0.3576 * l[1] + 0.1805 * l[2]) / 0.9505);
    let y = f(0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2]);
    let z = f((0.0193 * l[0] + 0.1192 * l[1] + 0.9505 * l[2]) / 1.089);
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

/// How far apart two colours are to the eye.
fn apart(a: V3, b: V3) -> f64 {
    let (a, b) = (lab(a), lab(b));
    ((a[0] - b[0]) * (a[0] - b[0]) + (a[1] - b[1]) * (a[1] - b[1]) + (a[2] - b[2]) * (a[2] - b[2])).sqrt()
}

impl Palette {
    /// The paints for this fight's floor and its enemy's colour: whichever would not be seen on either is swapped.
    pub(super) fn new(p: &PictureCtx, k: usize) -> Palette {
        let t = p.show.grid.t_fight;
        let floor = p.venue_floor(0.0, 0.0, 1.6, t).unwrap_or(scene::CANVAS);
        let foe = p.col[1 - k];
        // on sand and wood yellow is lost
        let warm = floor[0] > 1.25 * floor[2];
        let guest = if warm { PURPLE } else { YELLOW };
        let mut of = [PINK, SKY, guest];
        let spare = [guest, YELLOW, PURPLE, ORANGE, WHITE, PINK, SKY];
        for i in 0..of.len() {
            let good = |q: &Paint| apart(q.wet, foe) > 33.0 && apart(q.dry, floor) > 24.0;
            if good(&of[i]) {
                continue;
            }
            if let Some(q) = spare.iter().find(|q| good(q) && !of.contains(q)) {
                of[i] = *q;
            }
        }
        Palette {
            of: [of[0], of[1], of[2], SKY, BLACK],
            edge: if p.dark_floor() > 0.0 { PALE } else { INK },
        }
    }

    pub(super) fn at(&self, i: i64) -> Paint {
        self.of[(i.max(0) as usize).min(self.of.len() - 1)]
    }
}

// ------------------------------------------------------------------ the floor's grid

/// The floor from `-HALF` to `HALF` both ways, `CELLS` a unit.
const HALF: f64 = 3.06;
const CELLS: f64 = 88.0;
const N: usize = (2.0 * HALF * CELLS) as usize;

fn cell(q: W2) -> Option<usize> {
    let (x, y) = ((q[0] + HALF) * CELLS, (q[1] + HALF) * CELLS);
    (x >= 0.0 && y >= 0.0 && x < N as f64 && y < N as f64).then(|| y as usize * N + x as usize)
}

/// One cell of a daub: when it is painted, how far from the daub's middle line it is (0 to 1), whether a bristle's track
/// runs there.
#[derive(Clone, Copy, Debug)]
struct Cell {
    i: u32,
    t: f32,
    out: f32,
    track: bool,
}

/// A patch of paint on the floor.
#[derive(Clone, Debug)]
pub(super) struct Daub {
    cells: Vec<Cell>,
    pub(super) paint: Paint,
    /// When it is dry, and when it has shrunk away.
    pub(super) dry: f64,
    pub(super) gone: f64,
    /// Its first moment.
    pub(super) t0: f64,
    /// Whether it comes back in the finished picture, and when that is.
    pub(super) back: Option<f64>,
    /// Never dry, never old: the black of an eye, the light in it.
    pub(super) plain: bool,
}

/// Draws a [`Daub`] cell by cell.
pub(super) struct Hand {
    seen: Vec<u32>,
    turn: u32,
    cells: Vec<Cell>,
}

impl Hand {
    pub(super) fn new() -> Hand {
        Hand {
            seen: vec![0; N * N],
            turn: 0,
            cells: Vec::new(),
        }
    }

    fn cell(&mut self, q: W2, t: f64, out: f64, track: bool) {
        let Some(i) = cell(q) else { return };
        if self.seen[i] == self.turn {
            return;
        }
        self.seen[i] = self.turn;
        self.cells.push(Cell {
            i: i as u32,
            t: t as f32,
            out: out as f32,
            track,
        });
    }

    fn start(&mut self) {
        self.turn += 1;
        self.cells.clear();
    }

    fn done(&mut self, paint: Paint, t0: f64) -> Daub {
        Daub {
            cells: std::mem::take(&mut self.cells),
            paint,
            dry: f64::MAX,
            gone: f64::MAX,
            t0,
            back: None,
            plain: false,
        }
    }

    /// A blob `r` wide round `c`, painted at `t` from its middle out (`grow` seconds), its rim uneven by `rough`.
    pub(super) fn blob(&mut self, c: W2, r: f64, t: f64, grow: f64, rough: f64, seed: u64) {
        let ph = [rnd(seed, 1), rnd(seed, 2), rnd(seed, 3)].map(|v| v * TAU);
        let most = r * (1.0 + rough);
        let n = (most * CELLS).ceil() as i64;
        for j in -n..=n {
            for i in -n..=n {
                let d = [i as f64 / CELLS, j as f64 / CELLS];
                let far = dmath::hypot(d[0], d[1]);
                let a = dmath::atan2(d[1], d[0]);
                let rim = r
                    * (1.0
                        + rough
                            * (0.5 * dmath::sin(3.0 * a + ph[0])
                                + 0.3 * dmath::sin(5.0 * a + ph[1])
                                + 0.2 * dmath::sin(8.0 * a + ph[2])));
                if far <= rim {
                    self.cell([c[0] + d[0], c[1] + d[1]], t + grow * far / r, far / rim, false);
                }
            }
        }
    }

    /// Specks thrown out round `c`.
    pub(super) fn specks(&mut self, c: W2, r: f64, n: usize, t: f64, seed: u64) {
        for j in 0..n {
            let s = seed + 31 * j as u64;
            let a = TAU * rnd(s, 1);
            let far = r * (1.1 + 0.9 * rnd(s, 2));
            let q = [c[0] + far * dmath::cos(a), c[1] + far * dmath::sin(a)];
            self.blob(
                q,
                0.035 + 0.06 * rnd(s, 3) * rnd(s, 4),
                t + 0.05 + 0.1 * rnd(s, 5),
                0.02,
                0.0,
                s,
            );
        }
    }

    /// A stroke along `way` (places and moments), `w` wide on either side of it. Its last end is ragged; `rough` (0 to 1) says how
    /// much.
    pub(super) fn stroke(&mut self, way: &[(W2, f64)], w: f64, rough: f64, seed: u64) {
        let way = dense(way);
        let n = way.len();
        if n < 3 {
            return;
        }
        let long = n as f64 * STEP;
        const TRACKS: usize = 9;
        // each bristle runs dry somewhere before the end, and leaves its track here and there
        let ends: [f64; TRACKS] = std::array::from_fn(|k| {
            let k = k as f64;
            let side = 0.3 + (k - 4.0).abs() / 4.0;
            long - rough * (0.75_f64).min(0.24 * long) * rnd(seed, 40 + k as u64) * side
        });
        let runs: [(f64, f64); TRACKS] = std::array::from_fn(|k| {
            let a = rnd(seed, 60 + k as u64);
            (a * 0.35 * long, (0.45 + 0.5 * rnd(seed, 80 + k as u64)) * long)
        });
        let m = (w * CELLS * 1.6).ceil() as i64;
        // (its last bit is drawn the way it came in, or its bristles would cross)
        let last = n.saturating_sub((0.8 / STEP) as usize).max(n / 2);
        for i in 0..n {
            let j = i.min(last);
            let (a, b) = (way[j.saturating_sub(16)].0, way[(j + 16).min(n - 1)].0);
            let d = [b[0] - a[0], b[1] - a[1]];
            let l = dmath::hypot(d[0], d[1]);
            if l < 1e-9 {
                continue;
            }
            let nor = [-d[1] / l, d[0] / l];
            let s = i as f64 * STEP;
            let (q, t) = way[i];
            // it swells and thins a little
            let wide = w * (1.0 + 0.07 * dmath::sin(5.0 * s + 6.0 * rnd(seed, 5)) + 0.05 * dmath::sin(11.0 * s));
            for j in -m..=m {
                let o = j as f64 / m as f64;
                let k = (((o + 1.0) / 2.0 * TRACKS as f64) as usize).min(TRACKS - 1);
                if s > ends[k] {
                    continue;
                }
                let mid = ((o + 1.0) / 2.0 * TRACKS as f64 - k as f64 - 0.5).abs() < 0.17;
                let track = mid && k % 2 == 1 && s > runs[k].0 && s < runs[k].1;
                self.cell([q[0] + nor[0] * o * wide, q[1] + nor[1] * o * wide], t, o.abs(), track);
            }
        }
    }

    /// A shape with corners, all at once.
    pub(super) fn shape(&mut self, pts: &[W2], t: f64) {
        let lo = |i: usize| pts.iter().map(|p| p[i]).fold(f64::MAX, f64::min);
        let hi = |i: usize| pts.iter().map(|p| p[i]).fold(f64::MIN, f64::max);
        let (mut y, y1, x0, x1) = (lo(1), hi(1), lo(0), hi(0));
        while y <= y1 {
            let mut x = x0;
            while x <= x1 {
                let mut odd = false;
                for j in 0..pts.len() {
                    let (a, b) = (pts[j], pts[(j + 1) % pts.len()]);
                    if (a[1] <= y) != (b[1] <= y) && x < a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) {
                        odd = !odd;
                    }
                }
                if odd {
                    self.cell([x, y], t, 0.5, false);
                }
                x += 0.8 / CELLS;
            }
            y += 0.8 / CELLS;
        }
    }

    /// What `draw` has drawn, as a daub.
    pub(super) fn daub(&mut self, paint: Paint, t0: f64, draw: impl FnOnce(&mut Hand)) -> Daub {
        self.start();
        draw(self);
        self.done(paint, t0)
    }
}

/// (Under a cell of the grid, or a stroke has holes.)
const STEP: f64 = 0.0065;

/// A way with a point every [`STEP`], its corners a little rounded.
fn dense(way: &[(W2, f64)]) -> Vec<(W2, f64)> {
    let mut a: Vec<(W2, f64)> = Vec::new();
    for w in way.windows(2) {
        let ((p, t0), (q, t1)) = (w[0], w[1]);
        let l = dmath::hypot(q[0] - p[0], q[1] - p[1]);
        let n = (l / STEP).round() as usize;
        for i in 0..n {
            let u = i as f64 / n as f64;
            a.push(([p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u], t0 + (t1 - t0) * u));
        }
    }
    // (a running mean, twice)
    for _ in 0..2 {
        let b = a.clone();
        const R: usize = 16;
        for i in 0..a.len() {
            let r = R.min(i).min(a.len() - 1 - i);
            let m = (2 * r + 1) as f64;
            let sum = b[i - r..=i + r]
                .iter()
                .fold([0.0; 2], |s, q| [s[0] + q.0[0], s[1] + q.0[1]]);
            a[i].0 = [sum[0] / m, sum[1] / m];
        }
    }
    a
}

/// How a daub looks at one moment: `None`, not at all.
struct Tone {
    col: V3,
    dark: V3,
    light: V3,
    /// An ink edge and a gloss.
    wet: bool,
    /// How much of its width is there, and up to which moment it is painted.
    wide: f64,
    until: f64,
    /// How far soaked in.
    old: f64,
}

/// Beats from dry to old.
const AGES: f64 = 7.0;
/// Seconds a daub takes to shrink away.
pub(super) const SHRINKS: f64 = 0.5;

impl Daub {
    /// Which cells it covers.
    pub(super) fn cover(&self) -> impl Iterator<Item = u32> + '_ {
        self.cells.iter().map(|c| c.i)
    }

    fn tone(&self, t: f64, beat: f64) -> Option<Tone> {
        let (wet, dry) = (self.paint.wet, self.paint.dry);
        if let Some(b) = self.back.filter(|b| t >= *b) {
            // in the finished picture
            let u = (t - b) / 0.22;
            return Some(Tone {
                col: wet,
                dark: wet.map(|v| 0.72 * v),
                light: mix(wet, [255.0; 3], 0.6),
                wet: !self.plain,
                wide: ss(0.0, 1.0, u),
                until: f64::MAX,
                old: 0.0,
            });
        }
        if t < self.t0 || t >= self.gone {
            return None;
        }
        let wide = 1.0 - ss(self.gone - SHRINKS, self.gone, t);
        let is_wet = t < self.dry || self.plain;
        let col = if is_wet { wet } else { dry };
        Some(Tone {
            col,
            dark: col.map(|v| if is_wet { 0.74 * v } else { 0.84 * v }),
            light: mix(col, [255.0; 3], 0.6),
            wet: is_wet && !self.plain,
            wide,
            until: t,
            old: if self.plain {
                0.0
            } else {
                0.42 * ss(self.dry + 0.6 * AGES * beat, self.dry + AGES * beat, t)
            },
        })
    }
}

/// All the paint of a fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Floor {
    pub(super) daubs: Vec<Daub>,
    pub(super) palette: Palette,
    /// When all of it is washed off.
    pub(super) washed: f64,
}

impl Floor {
    /// Paints the lit canvas. `over` says what lies on a place instead of paint (a hole).
    pub(super) fn paint(&self, col: &mut [V3], c: &CanvasCtx<'_>, t: f64, beat: f64) {
        let left = 1.0 - ss(self.washed, self.washed + SHRINKS, t);
        if left <= 0.0 {
            return;
        }
        let tones: Vec<Option<Tone>> = self
            .daubs
            .iter()
            .map(|d| {
                d.tone(t, beat).map(|q| Tone {
                    wide: q.wide * left,
                    ..q
                })
            })
            .collect();
        if tones.iter().all(Option::is_none) {
            return;
        }
        // which daub's paint lies on every cell of the grid (twice its number, and 1 for a track)
        let mut grid = vec![0u16; N * N];
        for (n, (d, tone)) in self.daubs.iter().zip(&tones).enumerate() {
            let Some(tone) = tone else { continue };
            let code = 2 * (n as u16 + 1);
            let (until, wide) = (tone.until as f32, tone.wide as f32);
            for q in &d.cells {
                if q.t <= until && q.out <= wide {
                    grid[q.i as usize] = code + u16::from(q.track);
                }
            }
        }
        // and on every pixel of the canvas
        let mut on = vec![0u16; W * H];
        for j in 0..col.len() {
            if let Some(i) = cell([c.sxp[j], c.szp[j]]) {
                on[c.ys[j] * W + c.xs[j]] = grid[i];
            }
        }
        let at = |x: usize, y: usize, d: (i64, i64)| -> usize {
            let (u, v) = (x as i64 + d.0, y as i64 + d.1);
            if u < 0 || v < 0 || u >= W as i64 || v >= H as i64 {
                return 0;
            }
            usize::from(on[v as usize * W + u as usize] / 2)
        };
        let tone = |n: usize| n.checked_sub(1).and_then(|n| tones[n].as_ref());
        for (j, out) in col.iter_mut().enumerate() {
            let (x, y) = (c.xs[j], c.ys[j]);
            let code = on[y * W + x];
            let me = usize::from(code / 2);
            // the ink round wet paint lies outside it
            let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&d| {
                let n = at(x, y, d);
                n > me && tone(n).is_some_and(|q| q.wet)
            });
            if edge {
                *out = self.palette.edge;
                continue;
            }
            let Some(q) = tone(me) else { continue };
            let now = if q.wet {
                let up = |n: i64| at(x, y, (0, n)) != me;
                if up(1) || up(2) {
                    q.dark
                } else if !up(-1) && (up(-2) || up(-3)) {
                    q.light
                } else if code & 1 == 1 {
                    mix(q.col, q.dark, 0.6)
                } else {
                    q.col
                }
            } else if code & 1 == 1 {
                q.dark
            } else {
                q.col
            };
            *out = mix(now, *out, q.old);
        }
    }
}
