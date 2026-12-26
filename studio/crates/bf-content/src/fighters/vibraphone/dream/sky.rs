//! The night that lies where the floor was: the floor's boards fold down into it one after another and fold up again in the
//! morning, stars that jump when a bar is struck, and the hall round the ring, which goes dark with it.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{self, H, W};
use bf_picture::img::Img;
use bf_picture::look::CanvasCtx;
use bf_picture::scene::AP;

use super::super::draw::{P2, W2, WHITE, lerp, mix, put, px, rnd, spans, ss};
use super::run::{FLOOR, Run};

/// The night, from the far corner to the near one, and the morning's bands, the lowest first.
const NIGHT: [V3; 3] = [[14.0, 16.0, 50.0], [18.0, 22.0, 60.0], [26.0, 30.0, 78.0]];
const MORNING: [V3; 5] = [
    [52.0, 48.0, 104.0],
    [104.0, 80.0, 132.0],
    [170.0, 122.0, 150.0],
    [222.0, 168.0, 158.0],
    [246.0, 214.0, 178.0],
];
/// The canvas inside its bright rim, and the floor's boards.
const EDGE: f64 = AP - 0.1;
const BOARDS: usize = 12;
const WIDE: f64 = 2.0 * EDGE / BOARDS as f64;

/// The bright stars: where the bars leave some night to see (ring frame), and how long their rays are.
const BRIGHT: [(W2, f64); 17] = [
    ([-2.88, -2.05], 3.0),
    ([-2.95, -0.75], 2.0),
    ([-2.82, 0.55], 3.0),
    ([-2.95, 1.75], 2.0),
    ([-2.72, 2.8], 3.0),
    ([-1.35, 2.75], 2.0),
    ([-0.1, 2.9], 3.0),
    ([1.25, 2.8], 2.0),
    ([2.75, 2.2], 3.0),
    ([2.9, 0.7], 2.0),
    ([2.78, -0.75], 3.0),
    ([1.75, -2.95], 3.0),
    ([1.15, -2.55], 2.0),
    ([0.35, -2.9], 3.0),
    ([-0.55, -2.75], 2.0),
    ([-1.35, -2.95], 3.0),
    ([2.95, -1.75], 2.0),
];
/// And those round the ring (on the picture), clear of the sheep, of what is written, and of the fighters' names.
const ROUND: [(P2, f64); 18] = [
    ((26.0, 34.0), 3.0),
    ((74.0, 20.0), 2.0),
    ((128.0, 42.0), 2.0),
    ((236.0, 30.0), 3.0),
    ((290.0, 50.0), 2.0),
    ((338.0, 22.0), 3.0),
    ((318.0, 104.0), 3.0),
    ((346.0, 146.0), 2.0),
    ((300.0, 152.0), 2.0),
    ((22.0, 150.0), 3.0),
    ((60.0, 172.0), 2.0),
    ((12.0, 206.0), 2.0),
    ((344.0, 214.0), 3.0),
    ((18.0, 362.0), 3.0),
    ((58.0, 402.0), 2.0),
    ((330.0, 372.0), 3.0),
    ((292.0, 410.0), 2.0),
    ((348.0, 422.0), 2.0),
];

/// The ring's own dither (0 to 1).
fn bayer(x: usize, y: usize) -> f64 {
    config::bayer_full().px(x, y)[0]
}

/// A star over the ring's night, or (`hall`) one up in the dark over the stands, where it is a place on the picture.
#[derive(Clone, Copy, Debug)]
struct Star {
    at: W2,
    big: bool,
    ph: f64,
    hue: V3,
    /// How long its rays are, if it is one of the bright ones.
    rays: Option<f64>,
}

/// The sky of every dream.
#[derive(Clone, Debug, Default)]
pub(super) struct Sky {
    floor: Vec<Star>,
    hall: Vec<Star>,
    round: Vec<Star>,
}

impl Sky {
    pub(super) fn new() -> Sky {
        let star = |s: u64, at: W2| Star {
            at,
            rays: None,
            big: rnd(s, 3) < 0.16,
            ph: rnd(s, 4),
            hue: [WHITE, [196.0, 214.0, 255.0], [255.0, 236.0, 200.0]][(rnd(s, 5) * 3.0) as usize % 3],
        };
        let bright = |s: u64, at: W2, long: f64| Star {
            rays: Some(long),
            ..star(s, at)
        };
        Sky {
            floor: (0..150)
                .map(|i| {
                    let v = |n: u64| lerp(-EDGE + 0.1, EDGE - 0.1, rnd(900 + i, n));
                    star(900 + i, [v(1), v(2)])
                })
                .chain((1200..).zip(BRIGHT).map(|(s, (at, long))| bright(s, at, long)))
                .collect(),
            round: (1300..)
                .zip(ROUND)
                .map(|(s, (at, long))| bright(s, [at.0, at.1], long))
                .collect(),
            hall: (0..130)
                .map(|i| {
                    let s = 2100 + i;
                    star(s, [rnd(s, 1) * W as f64, rnd(s, 2) * H as f64])
                })
                .collect(),
        }
    }
}

/// How far board `i` (from the left) is folded down at `t`: 0 it lies there, 1 it is gone.
fn folded(r: &Run, i: usize, t: f64) -> f64 {
    let v = i as f64 / (BOARDS - 1) as f64;
    let dur = 0.55;
    let from = lerp(FLOOR.0, FLOOR.1 - dur, v);
    let down = ss(from, from + dur, r.beats(t));
    // in the morning the ones the enemy flies to come up first
    let back = 0.28 + 0.44 * (1.0 - v);
    down * (1.0 - ss(back, back + 0.26, r.dawn(t)))
}

/// How much of a board's width still shows, folded as far as `f`.
fn shows(f: f64) -> f64 {
    dmath::cos(0.5 * PI * f)
}

/// Whether the floor is gone altogether.
pub(super) fn open(r: &Run, t: f64) -> bool {
    (0..BOARDS).all(|i| folded(r, i, t) > 0.999)
}

/// The night on the canvas, pixel by pixel.
pub(super) fn paint(r: &Run, t: f64, col: &mut [V3], c: &CanvasCtx<'_>) {
    let fold: [(f64, f64); BOARDS] = std::array::from_fn(|i| {
        let f = folded(r, i, t);
        (f, shows(f))
    });
    if fold.iter().all(|f| f.0 <= 0.0) {
        return;
    }
    let dawn = r.dawn(t);
    let hush = 1.0 - 0.22 * r.hush(t);
    // the bands of the morning, one row after another, each frayed into the next
    let mut row = (usize::MAX, 9);
    let mut sky = NIGHT[1];
    let (top, tall) = (150.0, 290.0);
    for (j, out) in col.iter_mut().enumerate() {
        let (x, z) = (c.sxp[j], c.szp[j]);
        if x.abs().max(z.abs()) > EDGE {
            continue;
        }
        let v = (x + EDGE) / WIDE;
        let i = (v as usize).min(BOARDS - 1);
        let u = v - i as f64;
        let (f, w) = fold[i];
        if f < 1.0 && u < w {
            if f > 0.0 {
                // it turns away from the light, its loose edge catches it
                let k = if w - u < 0.09 { 1.25 } else { 1.0 - 0.5 * f };
                *out = out.map(|v| v * k);
            }
            continue;
        }
        let dot = c.xs[j] % 4;
        if (c.ys[j], dot) != row {
            row = (c.ys[j], dot);
            let fray = (bayer(c.xs[j], c.ys[j]) - 0.5) * 0.16;
            let y = ((c.ys[j] as f64 - top) / tall + 0.3 * fray).clamp(0.0, 0.999);
            let night = NIGHT[(y * 3.0) as usize].map(|v| v * hush);
            sky = if dawn <= 0.0 {
                night
            } else {
                // it comes from below, band after band
                let m = 7.4 * dawn - 3.4 * (1.0 - y) + 4.0 * fray;
                if m <= 0.0 {
                    night
                } else {
                    MORNING[(m as usize).min(MORNING.len() - 1)]
                }
            };
        }
        // the boards' shadow just under their edge
        let k = if f < 1.0 && u - w < 0.12 { 0.55 } else { 1.0 };
        *out = sky.map(|v| v * k);
    }
}

/// Puts back what a drawing of the depth has laid over the boards that lie, and beyond the canvas.
pub(super) fn over_floor(r: &Run, cam: &Cam, t: f64, arr: &mut Img<f32>, was: &Img<f32>, rows: (usize, usize)) {
    let mut back = |x: i64, y: i64| {
        let i = (y as usize * W + x as usize) * 3;
        arr.data[i..i + 3].copy_from_slice(&was.data[i..i + 3]);
    };
    for i in 0..BOARDS {
        let w = shows(folded(r, i, t));
        if w > 0.001 {
            let a = -EDGE + WIDE * i as f64;
            let b = a + WIDE * w;
            let q = [[a, -EDGE], [b, -EDGE], [b, EDGE], [a, EDGE]].map(|q| px(cam, q, 0.0));
            spans(&q, &mut back);
        }
    }
    // (the canvas is a diamond: left of it and right of it, row by row)
    let rim = inside(cam);
    for (y, &(a, b)) in rim.iter().enumerate().take(rows.1).skip(rows.0) {
        for x in (0..a).chain(b..W) {
            back(x as i64, y as i64);
        }
    }
}

/// From which column to which the canvas goes, row by row.
fn inside(cam: &Cam) -> Vec<(usize, usize)> {
    let mut rows = vec![(W, W); H];
    let q = [[-EDGE, -EDGE], [EDGE, -EDGE], [EDGE, EDGE], [-EDGE, EDGE]].map(|q| px(cam, q, 0.0));
    spans(&q, |x, y| {
        let r = &mut rows[y as usize];
        let x = x as usize;
        if r.0 == W {
            *r = (x, x + 1);
        } else {
            r.1 = r.1.max(x + 1);
        }
    });
    rows
}

impl Sky {
    /// The hall goes dark round the ring, and stars come out in it.
    pub(super) fn hall(&self, r: &Run, cam: &Cam, t: f64, arr: &mut Img<f32>) {
        let n = r.night(t);
        if n <= 0.0 {
            return;
        }
        let rim = inside(cam);
        let k = (1.0 - 0.7 * n) as f32;
        let add = [7.0, 10.0, 32.0].map(|v| (v * n) as f32);
        for (y, &(a, b)) in rim.iter().enumerate() {
            for x in (0..a).chain(b..W) {
                let i = (y * W + x) * 3;
                for (d, p) in arr.data[i..i + 3].iter_mut().zip(add) {
                    *d = *d * k + p;
                }
            }
        }
        for s in &self.hall {
            let (x, y) = (s.at[0] as i64, s.at[1] as i64);
            let (a, b) = rim[(y as usize).min(H - 1)];
            if (a..b).contains(&(x as usize)) {
                continue;
            }
            let come = ss(0.6 + 1.4 * s.ph, 1.2 + 1.4 * s.ph, r.beats(t)) * ss(0.45, 0.1, r.dawn(t));
            let glow = 0.55 + 0.25 * dmath::sin(TAU * (0.25 * r.clock(t) + s.ph));
            twinkle(arr, (x, y), s, come * glow);
        }
    }

    /// The stars where the floor was. Every blow sends a wave through them, out from the bar it falls on.
    pub(super) fn stars(&self, r: &Run, cam: &Cam, t: f64, arr: &mut Img<f32>) {
        let dawn = r.dawn(t);
        for s in &self.floor {
            // they come out as the floor goes, and the morning washes them out from below
            let low = (s.at[0] + s.at[1]) / (2.0 * EDGE);
            let a = 1.0 - ss(0.1 + 0.16 * (1.0 - low), 0.24 + 0.16 * (1.0 - low), dawn);
            if a <= 0.0 {
                continue;
            }
            let mut p: P2 = px(cam, s.at, 0.0);
            let mut lit = 0.0;
            for b in r.blows.iter().filter(|b| b.t <= t && t - b.t < 1.2) {
                let d = dmath::hypot(s.at[0] - b.at[0], s.at[1] - b.at[1]);
                let age = t - b.t - 0.045 * d;
                let big = if b.note == 6 {
                    1.9
                } else if b.note == 5 {
                    1.3
                } else {
                    1.0
                };
                if (0.0..0.34).contains(&age) {
                    let u = age / 0.34;
                    p.1 -= big * (9.0 - 1.0 * d) * dmath::sin(PI * u);
                    lit = f64::max(lit, 1.0 - u);
                }
            }
            if let Some(long) = s.rays {
                let wink = 0.5 + 0.5 * dmath::sin(TAU * (0.25 * r.clock(t) + s.ph));
                shine(arr, p, long + 1.6 * lit, s.hue, a * (0.72 + 0.28 * wink.max(lit)));
                continue;
            }
            let glow = 0.62 + 0.25 * dmath::sin(TAU * (0.25 * r.clock(t) + s.ph)) + 0.5 * lit;
            twinkle(arr, (p.0.round() as i64, p.1.round() as i64), s, a * glow.min(1.0));
        }
    }
}

impl Sky {
    /// The bright ones round the ring, over the light that is down there (they shine by themselves).
    pub(super) fn round(&self, r: &Run, t: f64, arr: &mut Img<f32>) {
        for s in &self.round {
            let from = 0.9 + 1.5 * s.ph;
            let a = ss(from, from + 0.7, r.beats(t)) * ss(0.4, 0.05, r.dawn(t));
            if a > 0.0 {
                let wink = 0.5 + 0.5 * dmath::sin(TAU * (0.25 * r.clock(t) + s.ph));
                shine(
                    arr,
                    (s.at[0], s.at[1]),
                    s.rays.unwrap_or(2.0),
                    s.hue,
                    a * (0.5 + 0.3 * wink),
                );
            }
        }
    }
}

/// A bright star: a white heart and four rays, `long` pixels each, that come out of it as it lights up.
fn shine(arr: &mut Img<f32>, c: P2, long: f64, hue: V3, a: f64) {
    let (x, y) = (c.0.round() as i64, c.1.round() as i64);
    let far = (long * a.min(1.0)).round() as i64;
    for i in 1..=far {
        let k = a * (1.0 - 0.75 * i as f64 / (far + 1) as f64);
        for (u, v) in [(i, 0), (-i, 0), (0, i), (0, -i)] {
            put(arr, x + u, y + v, mix(hue, [120.0, 140.0, 230.0], 0.3), k);
        }
    }
    put(arr, x, y, WHITE, a);
}

/// One star: a pixel, or a small cross.
fn twinkle(arr: &mut Img<f32>, (x, y): (i64, i64), s: &Star, a: f64) {
    put(arr, x, y, s.hue, a);
    if s.big {
        for (i, j) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            put(arr, x + i, y + j, mix(s.hue, [120.0, 140.0, 230.0], 0.5), 0.6 * a);
        }
    }
}

/// The shimmer as it falls asleep and as it wakes, softly in and softly out. The balls stay as they are.
pub(super) fn wave(r: &Run, t: f64, arr: &mut Img<f32>, balls: &[(P2, f64)]) {
    let b = r.beats(t);
    let sleep = ss(0.0, 0.7, b) * (1.0 - ss(2.1, 3.0, b));
    let wake = {
        let d = r.dawn(t);
        ss(0.0, 0.22, d) * (1.0 - ss(0.55, 0.95, d))
    };
    let (amp, run) = if wake > 0.0 {
        (6.0 * wake, 1.6 * b)
    } else {
        // the motor starts from standstill
        (6.0 * sleep, 0.45 * b * b)
    };
    ripple(arr, amp, run, balls);
}

/// The dream's shimmer: every row of the ring's picture slides to and fro by up to `amp` pixels, a wave that has run down it
/// `run` times, round the `balls` (their middles and radii).
pub(in super::super) fn ripple(arr: &mut Img<f32>, amp: f64, run: f64, balls: &[(P2, f64)]) {
    if amp < 0.4 {
        return;
    }
    let mut row = [0.0f32; 3 * W];
    for y in 118..452usize {
        let ends = ss(118.0, 160.0, y as f64) * (1.0 - ss(420.0, 452.0, y as f64));
        let off = amp * ends * dmath::sin(TAU * (y as f64 / 46.0 - run));
        if off.abs() < 0.5 {
            continue;
        }
        let at = y * W * 3;
        row.copy_from_slice(&arr.data[at..at + 3 * W]);
        for x in 0..W {
            // (only the ring: a diamond on the picture)
            let out = (x as f64 - 179.0).abs() / 178.0 + (y as f64 - 288.0).abs() / 152.0;
            let mut m = 1.0 - ss(1.0, 1.14, out);
            for &(c, rad) in balls {
                let d = dmath::hypot(x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
                m *= ss(rad + 9.0, rad + 34.0, d);
            }
            let from = x as i64 + (off * m).round() as i64;
            if from != x as i64 {
                let from = 3 * from.clamp(0, W as i64 - 1) as usize;
                arr.data[at + 3 * x..at + 3 * x + 3].copy_from_slice(&row[from..from + 3]);
            }
        }
    }
}
