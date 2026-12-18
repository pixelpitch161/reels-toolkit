//! VOICE's try-out VM26, karaoke (`bf_sim::brain::voice`), in the picture. A line of lyrics lies on the floor, each
//! word a plate of pixel letters read left to right on the screen; when the ball lands on a word its letters fill
//! with colour from left to right, as a karaoke screen's do, and the lit word glows and burns until the line is sung
//! out. The last word is bigger, and the big jump onto it comes down in a burst. Four themes, from `vk_line`:
//!
//! - 0 karaoke neon: dark plates rimmed in cyan; lit, the letters turn to pink-and-white neon tubes and spit sparks.
//! - 1 disco: the words are light-up dance-floor tiles, each its own colour, lit on the beat; mirror-ball glints.
//! - 2 80s: chrome letters on navy; lit, a sunset gradient in a magenta frame on a glowing neon grid.
//! - 3 bubblegum: mint pills with pink letters; lit, hot pink bubble letters, and bubbles float off them and pop.
//!
//! The plates are drawn on the canvas before the balls (they stand on the words); sparks, glints, bubbles, the
//! notes it sings and the slam's burst are drawn after them, hidden behind what stands in front.
//!
//! Its specials are drawn by their own files: DOO-WOP (`doowop.rs`), WORD STEPS (`steps.rs`) and the low,
//! EARTHQUAKE (`quake.rs`).

#![allow(clippy::too_many_arguments, clippy::too_many_lines)]

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_picture::bold::light;
use bf_picture::camera::V3;
use bf_picture::config::{BAYER, H, W};
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::look::VoiceLook;

#[path = "../horn/vfx.rs"]
#[allow(dead_code, clippy::duplicate_mod)]
mod vfx;

mod doowop;
mod quake;
mod steps;

pub(super) use quake::Mics;

use vfx::P2;

type W2 = [f64; 2];

// the engine's numbers (bf_sim::brain::voice)
const WORDS: usize = 7;
const LINE_BEATS: f64 = 8.0;
const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen on the floor, and toward the camera.
const U: W2 = [S2, -S2];
const D: W2 = [S2, S2];

/// Seconds a word takes to appear, to fill with colour when it lights, and to go out.
const APPEAR: f64 = 0.14;
const WIPE: f64 = 0.11;
const OUT: f64 = 0.28;
/// Seconds a landing's ring and a slam's burst last.
const RING_LIFE: f64 = 0.32;
const SLAM_LIFE: f64 = 0.55;
/// Seconds a sung note floats up.
const NOTE_LIFE: f64 = 0.75;
const WHITE: V3 = [255.0, 255.0, 255.0];

/// A quaver and two beamed quavers, 5 x 7 like the font.
const NOTE1: [&str; 7] = ["..##.", "..#.#", "..#..", "..#..", "###..", "###..", ".#..."];
const NOTE2: [&str; 7] = [".####", ".#..#", ".#..#", ".#..#", "##.##", "##.##", "....."];

// ------------------------------------------------------------------ small maths

fn mix(a: V3, b: V3, s: f64) -> V3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * s)
}

fn scale(a: V3, s: f64) -> V3 {
    a.map(|c| (c * s).clamp(0.0, 255.0))
}

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

fn rnd(seed: u64, n: u64) -> f64 {
    vfx::rnd(seed, n)
}

/// A point of the ring frame in the screen's floor axes.
fn ud(p: W2) -> W2 {
    [p[0] * U[0] + p[1] * U[1], p[0] * D[0] + p[1] * D[1]]
}

/// The dither of the canvas's light steps.
fn steps(c: &CanvasCtx<'_>, j: usize, v: f64) -> f64 {
    let b = BAYER[c.ys[j] % 4][c.xs[j] % 4];
    ((v * 3.0 + b).floor() / 3.0).clamp(0.0, 1.0)
}

// ------------------------------------------------------------------ the themes

/// A theme's colours.
struct Pal {
    /// A word not yet sung: its plate, rim and letters.
    plate: V3,
    plate_a: f64,
    rim: V3,
    rim_a: f64,
    ink: [V3; 3],
    ink_a: f64,
    /// A lit word: plate, rim, letters top / middle / bottom, their outline.
    lit_plate: V3,
    lit_rim: V3,
    lit_ink: [V3; 3],
    lit_out: V3,
    /// The big word's lit letters, rim and outline.
    big_ink: [V3; 3],
    big_rim: V3,
    big_out: V3,
    /// The light it casts, the big word's, and its sparks.
    glow: V3,
    big_glow: V3,
    spark: V3,
}

fn pal(theme: usize) -> Pal {
    match theme {
        // disco (the tiles' own colours are [`DISCO`])
        1 => Pal {
            plate: [26.0, 22.0, 40.0],
            plate_a: 0.9,
            rim: [120.0, 110.0, 150.0],
            rim_a: 0.8,
            ink: [[222.0, 222.0, 236.0]; 3],
            ink_a: 0.8,
            lit_plate: [255.0, 80.0, 180.0],
            lit_rim: [255.0, 240.0, 250.0],
            lit_ink: [WHITE, WHITE, [255.0, 240.0, 250.0]],
            lit_out: [40.0, 16.0, 52.0],
            big_ink: [WHITE, WHITE, [255.0, 246.0, 220.0]],
            big_rim: [255.0, 255.0, 255.0],
            big_out: [70.0, 40.0, 10.0],
            glow: [255.0, 120.0, 220.0],
            big_glow: [255.0, 210.0, 90.0],
            spark: WHITE,
        },
        // 80s: a dark plate with a magenta frame, then a sunset with chrome letters in a cyan frame
        2 => Pal {
            plate: [30.0, 10.0, 60.0],
            plate_a: 0.9,
            rim: [255.0, 60.0, 180.0],
            rim_a: 0.75,
            ink: [[236.0, 236.0, 255.0], [170.0, 170.0, 214.0], [226.0, 214.0, 255.0]],
            ink_a: 0.85,
            lit_plate: [255.0, 150.0, 60.0],
            lit_rim: [90.0, 236.0, 255.0],
            lit_ink: [[255.0, 255.0, 255.0], [170.0, 196.0, 240.0], [255.0, 210.0, 240.0]],
            lit_out: [36.0, 6.0, 64.0],
            big_ink: [[255.0, 255.0, 255.0], [170.0, 196.0, 240.0], [255.0, 210.0, 240.0]],
            big_rim: [120.0, 244.0, 255.0],
            big_out: [36.0, 6.0, 64.0],
            glow: [255.0, 90.0, 170.0],
            big_glow: [80.0, 220.0, 255.0],
            spark: [80.0, 230.0, 255.0],
        },
        // bubblegum
        3 => Pal {
            plate: [176.0, 238.0, 218.0],
            plate_a: 0.92,
            rim: WHITE,
            rim_a: 0.85,
            ink: [[240.0, 110.0, 176.0], [236.0, 96.0, 168.0], [222.0, 84.0, 156.0]],
            ink_a: 1.0,
            lit_plate: [255.0, 112.0, 186.0],
            lit_rim: [255.0, 226.0, 242.0],
            lit_ink: [WHITE, WHITE, [255.0, 236.0, 246.0]],
            lit_out: [196.0, 36.0, 120.0],
            big_ink: [WHITE, WHITE, [255.0, 240.0, 250.0]],
            big_rim: WHITE,
            big_out: [170.0, 20.0, 100.0],
            glow: [255.0, 120.0, 200.0],
            big_glow: [255.0, 150.0, 220.0],
            spark: [255.0, 214.0, 240.0],
        },
        // karaoke neon
        _ => Pal {
            plate: [14.0, 8.0, 34.0],
            plate_a: 0.85,
            rim: [70.0, 190.0, 255.0],
            rim_a: 0.6,
            ink: [[176.0, 224.0, 255.0], [160.0, 210.0, 250.0], [140.0, 196.0, 244.0]],
            ink_a: 0.85,
            lit_plate: [34.0, 6.0, 42.0],
            lit_rim: [255.0, 70.0, 200.0],
            lit_ink: [WHITE, [255.0, 214.0, 244.0], [255.0, 150.0, 226.0]],
            lit_out: [255.0, 40.0, 170.0],
            big_ink: [[255.0, 255.0, 230.0], [255.0, 242.0, 150.0], [255.0, 214.0, 70.0]],
            big_rim: [255.0, 210.0, 60.0],
            big_out: [255.0, 120.0, 20.0],
            glow: [255.0, 60.0, 200.0],
            big_glow: [255.0, 200.0, 60.0],
            spark: [255.0, 140.0, 230.0],
        },
    }
}

/// The disco floor's tiles, a colour a word; the big word is gold.
const DISCO: [V3; WORDS] = [
    [255.0, 70.0, 170.0],
    [50.0, 210.0, 255.0],
    [255.0, 214.0, 50.0],
    [80.0, 236.0, 110.0],
    [255.0, 136.0, 40.0],
    [168.0, 96.0, 255.0],
    [255.0, 196.0, 70.0],
];

/// The 80s sunset down a lit plate, `u` from its top (0) to its bottom (1).
fn sunset(u: f64) -> V3 {
    const STOPS: [(f64, V3); 4] = [
        (0.0, [255.0, 230.0, 96.0]),
        (0.35, [255.0, 150.0, 60.0]),
        (0.7, [240.0, 62.0, 132.0]),
        (1.0, [112.0, 26.0, 124.0]),
    ];
    let u = u.clamp(0.0, 1.0);
    for w in STOPS.windows(2) {
        let ((a, ca), (b, cb)) = (w[0], w[1]);
        if u <= b {
            return mix(ca, cb, (u - a) / (b - a));
        }
    }
    STOPS[3].1
}

/// The 80s chrome letters, a colour a row of the font: sky, a dark horizon, then the ground's glow.
const CHROME: [V3; 7] = [
    [255.0, 255.0, 255.0],
    [226.0, 238.0, 255.0],
    [168.0, 196.0, 242.0],
    [64.0, 50.0, 136.0],
    [255.0, 150.0, 214.0],
    [255.0, 206.0, 236.0],
    [255.0, 248.0, 252.0],
];

// ------------------------------------------------------------------ the fight's events

/// A word on the floor.
#[derive(Clone, Debug, Default)]
pub(super) struct Word {
    at: W2,
    text: String,
    lit: Option<f64>,
}

/// A line of lyrics.
#[derive(Clone, Debug, Default)]
pub(super) struct Line {
    t0: f64,
    /// Its lit words go out.
    t_end: f64,
    /// Knocked off it: the words not yet sung went out.
    t_break: Option<f64>,
    words: Vec<Word>,
}

/// A hop: when it left, when it lands, how high, and when it was cut short.
#[derive(Clone, Copy, Debug)]
struct Hop {
    t0: f64,
    t1: f64,
    lift: f64,
    cut: Option<f64>,
}

/// A slam: when, where, whether it hit.
#[derive(Clone, Copy, Debug)]
struct Slam {
    t: f64,
    at: W2,
    r: f64,
}

/// What the picture reads off the fight's events.
#[derive(Clone, Debug, Default)]
pub(super) struct Lab {
    pub(super) theme: usize,
    lines: Vec<Line>,
    hops: Vec<Hop>,
    /// Landings: when, where, which word of which line.
    lands: Vec<(f64, W2, usize, usize)>,
    /// Burns: when, which line and word.
    burns: Vec<(f64, usize, usize)>,
    slams: Vec<Slam>,
    /// DOO-WOP, each time it was sung.
    doo: Vec<doowop::Run>,
    /// WORD STEPS, each time it was sung.
    steps: Vec<steps::Run>,
    /// EARTHQUAKE (once a fight at most).
    quake: Vec<quake::Run>,
    beat: f64,
    t_ko: f64,
}

impl Lab {
    /// The events of fighter `k`.
    pub(super) fn read(p: &PictureCtx, k: usize) -> Lab {
        let beat = p.show.grid.beat;
        let mut lab = Lab {
            beat,
            t_ko: p.t_ko,
            ..Lab::default()
        };
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            let t = e.t;
            match e.kind.as_str() {
                "vk_line" => {
                    lab.theme = e.i(3).clamp(0, 3) as usize;
                    if let Some(last) = lab.lines.last_mut() {
                        last.t_end = last.t_end.min(t);
                    }
                    let words = (0..WORDS)
                        .map(|j| Word {
                            at: [e.f(5 + 2 * j), e.f(6 + 2 * j)],
                            text: e.s(5 + 2 * WORDS + j).to_string(),
                            lit: None,
                        })
                        .collect();
                    lab.lines.push(Line {
                        t0: t,
                        t_end: t + LINE_BEATS * beat,
                        t_break: None,
                        words,
                    });
                }
                "vk_land" => {
                    let i = e.i(3).clamp(0, WORDS as i64 - 1) as usize;
                    let n = lab.lines.len();
                    if let Some(line) = lab.lines.last_mut() {
                        line.words[i].lit = Some(t);
                        lab.lands.push((t, [e.f(4), e.f(5)], n - 1, i));
                    }
                }
                "vk_hop" => lab.hops.push(Hop {
                    t0: t,
                    t1: e.f(5),
                    lift: e.f(6),
                    cut: None,
                }),
                "vk_break" => {
                    if let Some(line) = lab.lines.last_mut() {
                        line.t_break = Some(t);
                    }
                    if let Some(h) = lab.hops.last_mut()
                        && h.t0 <= t
                        && t < h.t1
                    {
                        h.cut = Some(t);
                    }
                }
                "vk_burn" => {
                    let i = e.i(3).clamp(0, WORDS as i64 - 1) as usize;
                    if !lab.lines.is_empty() {
                        lab.burns.push((t, lab.lines.len() - 1, i));
                    }
                }
                "vk_slam" => lab.slams.push(Slam {
                    t,
                    at: [e.f(3), e.f(4)],
                    r: e.f(5),
                }),
                "vd_start" | "vd_shot" | "vd_hit" => doowop::read(&mut lab.doo, e),
                kind if kind.starts_with("vw_") => steps::read(&mut lab.steps, e),
                kind if kind.starts_with("vq_") => quake::read(&mut lab.quake, e),
                _ => {}
            }
        }
        lab
    }

    /// How high the ball is at `t`, and its squash (x, y): up in a hop's arc, stretched as it flies fast, a little
    /// squash when it lands; dropped quickly when the hop was cut short.
    pub(super) fn lift(&self, t: f64) -> (f64, f64, f64) {
        if let Some(h) = self.hops.iter().rev().find(|h| h.t0 <= t && t < h.t1 + 0.001) {
            let arc = |t: f64| {
                let u = ((t - h.t0) / (h.t1 - h.t0).max(1e-6)).clamp(0.0, 1.0);
                (h.lift * 4.0 * u * (1.0 - u), u)
            };
            if let Some(tc) = h.cut
                && t >= tc
            {
                let (l, _) = arc(tc);
                return (l * (1.0 - ((t - tc) / 0.16).min(1.0)), 1.0, 1.0);
            }
            let (l, u) = arc(t);
            let v = (1.0 - 2.0 * u).abs();
            let sy = 1.0 + 0.14 * v * h.lift.min(1.5);
            return (l, 1.0 / sy.sqrt(), sy);
        }
        // the squash of the last landing
        if let Some(&(tl, ..)) = self.lands.iter().rev().find(|l| l.0 <= t) {
            let age = t - tl;
            if age < 0.07 {
                let k = 1.0 - age / 0.07 * 0.3;
                return (0.0, 1.0 + 0.2 * k, 1.0 - 0.22 * k);
            }
            if age < 0.2 {
                let u = (age - 0.07) / 0.13;
                let s = 0.05 * dmath::sin(dmath::PI * u) * (1.0 - u);
                return (0.0, 1.0 - s, 1.0 + s);
            }
        }
        // a little bob on the beat while its singers sing, or while it sings the scale; a bounce while the floor
        // shakes under it
        let bob = doowop::lead_bob(&self.doo, t).max(steps::bob(&self.steps, t));
        (bob + quake::own_lift(&self.quake, t), 1.0, 1.0)
    }

    /// How high the enemy stands on WORD STEPS' stair at `t`, if it is on it, or bounces on EARTHQUAKE's floor.
    pub(super) fn foe_lift(&self, t: f64) -> Option<f64> {
        steps::lift(&self.steps, t).or_else(|| quake::foe_lift(&self.quake, t))
    }

    /// Whether its mic is out of the ball at `t` (EARTHQUAKE): the ball is drawn empty.
    pub(super) fn mic_out(&self, t: f64) -> bool {
        quake::out(&self.quake, t)
    }

    /// EARTHQUAKE's mic as a painter item at `f.t`: its depth, if it is out of the ball.
    pub(super) fn mic_item(&self, p: &PictureCtx, k: usize, f: &FrameCtx<'_>) -> Option<f64> {
        quake::item(&self.quake, p, k, f)
    }

    /// Draws EARTHQUAKE's mic (the painter item of [`Lab::mic_item`]).
    pub(super) fn draw_mic(&self, p: &PictureCtx, k: usize, mics: &Mics, f: &FrameCtx<'_>, fr: &mut Frame) {
        quake::draw_item(&self.quake, p, k, mics, f, fr);
    }

    /// The camera's jolts for one of its events (EARTHQUAKE's drop shakes the picture).
    pub(super) fn jolts(&self, e: &Event) -> Vec<(f64, f64)> {
        if e.kind == "vq_drop" {
            quake::jolts(&self.quake, e)
        } else {
            Vec::new()
        }
    }

    /// The lines on the floor at `t`.
    fn shown(&self, t: f64) -> impl Iterator<Item = (usize, &Line)> {
        let end = self.t_ko;
        self.lines
            .iter()
            .enumerate()
            .filter(move |(_, l)| l.t0 <= t && t < l.t_end.min(end) + OUT)
    }

    /// When a word of line `n` last burned someone, if it did lately.
    fn burned(&self, t: f64, n: usize, i: usize) -> Option<f64> {
        self.burns
            .iter()
            .rev()
            .find(|b| b.1 == n && b.2 == i && b.0 <= t)
            .map(|b| t - b.0)
            .filter(|&a| a < 0.3)
    }
}

/// How a word shows at `t`: how much of it shows, how far its colour has filled (0 to 1), and its burn's flare.
struct Show {
    a: f64,
    fill: f64,
    flare: f64,
    /// Pixels it is pressed down by the landing.
    press: i64,
}

fn show(lab: &Lab, line: &Line, n: usize, i: usize, t: f64) -> Option<Show> {
    let w = &line.words[i];
    let mut a = ss(line.t0, line.t0 + APPEAR, t);
    let end = line.t_end.min(lab.t_ko);
    a *= 1.0 - ss(end, end + OUT, t);
    let lit = w.lit.filter(|&tl| tl <= t);
    if lit.is_none() {
        // a word not yet sung goes out when it is knocked off the line, and at the line's end
        if let Some(tb) = line.t_break {
            a *= 1.0 - ss(tb, tb + 0.15, t);
        }
    }
    if a <= 0.01 {
        return None;
    }
    let fill = lit.map_or(0.0, |tl| ss(tl, tl + WIPE, t));
    let press = i64::from(lit.is_some_and(|tl| t - tl < 0.07)) * 2;
    let flare = lab.burned(t, n, i).map_or(0.0, |age| 1.0 - age / 0.3);
    Some(Show { a, fill, flare, press })
}

// ------------------------------------------------------------------ drawing on the screen (no depth)

fn put(arr: &mut Img<f32>, x: i64, y: i64, col: V3, a: f64) {
    if x < 0 || y < 0 || x >= W as i64 || y >= H as i64 || a <= 0.0 {
        return;
    }
    let i = (y as usize * W + x as usize) * 3;
    let a = a.min(1.0);
    for (c, v) in col.iter().enumerate() {
        arr.data[i + c] = (f64::from(arr.data[i + c]) * (1.0 - a) + v * a) as f32;
    }
}

/// Whether the pixel `(x, y)` of a `w` x `h` box is inside it with corners rounded by `r`.
fn in_box(x: i64, y: i64, w: i64, h: i64, r: f64) -> bool {
    if x < 0 || y < 0 || x >= w || y >= h {
        return false;
    }
    let (cx, cy) = (x as f64 + 0.5, y as f64 + 0.5);
    let dx = (r - cx).max(cx - (w as f64 - r)).max(0.0);
    let dy = (r - cy).max(cy - (h as f64 - r)).max(0.0);
    dx * dx + dy * dy <= r * r + 1e-9
}

/// A plate: its box at `(x0, y0)`, `w` x `h`, corners `r`; fill, then a rim `rw` pixels wide.
fn plate(
    arr: &mut Img<f32>,
    x0: i64,
    y0: i64,
    w: i64,
    h: i64,
    r: f64,
    fill: impl Fn(i64, i64) -> (V3, f64),
    rim: (V3, f64),
    rw: i64,
) {
    for y in 0..h {
        for x in 0..w {
            if !in_box(x, y, w, h, r) {
                continue;
            }
            let edge = !in_box(x - rw, y - rw, w - 2 * rw, h - 2 * rw, (r - rw as f64).max(0.0));
            let (c, a) = if edge { rim } else { fill(x, y) };
            put(arr, x0 + x, y0 + y, c, a);
        }
    }
}

/// The text `s` in the font at `sc` pixels a font pixel, its top left at `(x0, y0)`: each pixel's colour from
/// `ink(x, row)` (x from the text's left, row 0 to 6), an outline one pixel wide round the letters first.
fn text(
    arr: &mut Img<f32>,
    s: &str,
    x0: i64,
    y0: i64,
    sc: i64,
    ink: impl Fn(i64, usize) -> (V3, f64),
    out: Option<(V3, f64)>,
) {
    let cells: Vec<(i64, i64, usize)> = s
        .chars()
        .enumerate()
        .flat_map(|(ci, ch)| {
            let g = font::glyph(ch);
            (0..7).flat_map(move |gy| {
                (0..5).filter_map(move |gx| {
                    g.filter(|g| g[gy][gx])
                        .map(|_| ((ci as i64 * 6 + gx as i64) * sc, gy as i64 * sc, gy))
                })
            })
        })
        .collect();
    if let Some((oc, oa)) = out {
        for &(x, y, _) in &cells {
            for dy in -1..=sc {
                for dx in -1..=sc {
                    put(arr, x0 + x + dx, y0 + y + dy, oc, oa);
                }
            }
        }
    }
    for &(x, y, row) in &cells {
        for dy in 0..sc {
            for dx in 0..sc {
                let (c, a) = ink(x + dx, row);
                put(arr, x0 + x + dx, y0 + y + dy, c, a);
            }
        }
    }
}

/// A 5 x 7 picture (rows of `#`) at `(x0, y0)`, `sc` pixels a cell, with a dark outline, depth-tested.
fn sprite(arr: &mut Img<f32>, depth: &Img<f32>, rows: &[&str; 7], x0: f64, y0: f64, sc: f64, z: f64, col: V3, a: f64) {
    let sci = sc.round().max(1.0) as i64;
    let on = |gx: i64, gy: i64| {
        (0..5).contains(&gx) && (0..7).contains(&gy) && rows[gy as usize].as_bytes()[gx as usize] == b'#'
    };
    for gy in -1..8 {
        for gx in -1..6 {
            let set = on(gx, gy);
            let near = (-1..=1).any(|dy| (-1..=1).any(|dx| on(gx + dx, gy + dy)));
            if !set && !near {
                continue;
            }
            let (c, k) = if set { (col, a) } else { ([20.0, 8.0, 30.0], a * 0.7) };
            for dy in 0..sci {
                for dx in 0..sci {
                    let p = (x0 + (gx * sci + dx) as f64, y0 + (gy * sci + dy) as f64);
                    vfx::pix(arr, depth, p, z, c, k);
                }
            }
        }
    }
}

// ------------------------------------------------------------------ the look's hooks

impl VoiceLook {
    /// The floor's light: a pool of the word's colour under every lit word, a ring where it lands, the slam's
    /// shock across the floor; the 80s' neon grid under a lit word.
    pub(super) fn lab_canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        let lab = &self.lab;
        doowop::canvas(&lab.doo, p, self.k, ic, c);
        steps::canvas(&lab.steps, p, ic, c);
        quake::canvas(&lab.quake, p, self.k, ic, c);
        let t = c.t;
        let pl = pal(lab.theme);
        let theme = lab.theme;
        // the pools: (centre in u/d, half sizes, colour as light, strength)
        let mut pools: Vec<(W2, W2, V3, f64)> = Vec::new();
        for (n, line) in lab.shown(t) {
            for (i, w) in line.words.iter().enumerate() {
                let Some(sh) = show(lab, line, n, i, t) else {
                    continue;
                };
                if sh.fill <= 0.0 {
                    continue;
                }
                let big = i == WORDS - 1;
                let (hu, hd) = foot(&w.text, big);
                let col = match theme {
                    1 => DISCO[i],
                    _ if big => pl.big_glow,
                    _ => pl.glow,
                };
                let pulse = if theme == 1 { 0.75 + 0.25 * self.pulse(t) } else { 1.0 };
                let k = sh.a * sh.fill * (0.55 + 0.45 * sh.flare) * pulse;
                pools.push((ud(w.at), [hu + 0.45, hd + 0.4], light(col), k));
            }
        }
        let rings: Vec<(W2, f64, bool)> = lab
            .lands
            .iter()
            .filter(|l| l.0 <= t && t - l.0 < RING_LIFE)
            .map(|l| (l.1, (t - l.0) / RING_LIFE, l.3 == WORDS - 1))
            .collect();
        let slams: Vec<(W2, f64, f64)> = lab
            .slams
            .iter()
            .filter(|s| s.t <= t && t - s.t < SLAM_LIFE)
            .map(|s| (s.at, (t - s.t) / SLAM_LIFE, s.r))
            .collect();
        if pools.is_empty() && rings.is_empty() && slams.is_empty() {
            return;
        }
        let ring_col = light(pl.glow);
        let big_col = light(pl.big_glow);
        let cyan = light([60.0, 220.0, 255.0]);
        for (j, li) in ic.iter_mut().enumerate() {
            let (x, z) = (c.sxp[j], c.szp[j]);
            let q = ud([x, z]);
            for &(cq, half, col, k) in &pools {
                let (du, dd) = ((q[0] - cq[0]) / half[0], (q[1] - cq[1]) / half[1]);
                let e = (du * du + dd * dd).sqrt();
                if e < 1.0 {
                    let v = steps(c, j, (1.0 - e) * (1.0 - e)) * 0.5 * k;
                    for ch in 0..3 {
                        li[ch] += v * col[ch];
                    }
                    // the 80s: a neon grid on the floor under the lit word
                    if theme == 2 {
                        let gu = ((q[0] * 4.0).fract() - 0.5).abs();
                        let gd = ((q[1] * 4.0).fract() - 0.5).abs();
                        if gu > 0.4 || gd > 0.4 {
                            let g = (1.0 - e) * 0.9 * k;
                            for ch in 0..3 {
                                li[ch] += g * cyan[ch];
                            }
                        }
                    }
                }
            }
            for &(at, u, big) in &rings {
                let d = dmath::hypot(x - at[0], z - at[1]);
                let r = 0.35 + if big { 1.2 } else { 0.7 } * u;
                let band = 1.0 - (d - r).abs() / 0.08;
                if band > 0.0 {
                    let v = steps(c, j, band) * (1.0 - u) * 0.7;
                    let col = if big { big_col } else { ring_col };
                    for ch in 0..3 {
                        li[ch] += v * col[ch];
                    }
                }
            }
            for &(at, u, r_max) in &slams {
                let d = dmath::hypot(x - at[0], z - at[1]);
                // a flash under it, then the shock running out past its reach
                let r = 0.2 + (r_max + 0.4) * (1.0 - (1.0 - u) * (1.0 - u));
                let band = 1.0 - (d - r).abs() / 0.13;
                let mut v = 0.0;
                if band > 0.0 {
                    v += steps(c, j, band) * (1.0 - u) * 1.1;
                }
                if d < 0.9 && u < 0.4 {
                    v += steps(c, j, 1.0 - d / 0.9) * (1.0 - u / 0.4) * 0.8;
                }
                if theme == 2 && band <= 0.0 {
                    // the 80s: a second ring, cyan, just behind the first
                    let band2 = 1.0 - (d - r * 0.78).abs() / 0.08;
                    if band2 > 0.0 {
                        let w = steps(c, j, band2) * (1.0 - u) * 0.8;
                        for ch in 0..3 {
                            li[ch] += w * cyan[ch];
                        }
                    }
                }
                if v > 0.0 {
                    for ch in 0..3 {
                        li[ch] += v * big_col[ch];
                    }
                }
            }
        }
    }

    /// The words on the floor: plates of pixel letters, filled with colour from the left as it lands on them.
    pub(super) fn lab_overlay(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let lab = &self.lab;
        let t = f.t;
        let pl = pal(lab.theme);
        let dark = p.dark_floor();
        // the lines behind first (a broken line's lit words can lie under the next line's)
        for (n, line) in lab.shown(t) {
            // the far words first, so a near word's plate lies over a far one's
            let mut order: Vec<usize> = (0..WORDS).collect();
            order.sort_by(|&a, &b| ud(line.words[a].at)[1].total_cmp(&ud(line.words[b].at)[1]));
            for i in order {
                let w = &line.words[i];
                let Some(sh) = show(lab, line, n, i, t) else {
                    continue;
                };
                let big = i == WORDS - 1;
                let at = vfx::at(f.cam, w.at[0], w.at[1], 0.0);
                if !(at.s.0.is_finite() && at.s.1.is_finite()) {
                    continue;
                }
                self.word(arr, &pl, &w.text, i, big, at.s, &sh, t, dark);
            }
        }
    }

    /// One word's plate and letters, centred on the screen at `c`.
    fn word(&self, arr: &mut Img<f32>, pl: &Pal, s: &str, i: usize, big: bool, c: P2, sh: &Show, t: f64, dark: f64) {
        let theme = self.lab.theme;
        let n = s.chars().count() as i64;
        let sc: i64 = if big { 3 } else { 2 };
        let (px, py) = if big { (7, 5) } else { (5, 4) };
        let tw = 6 * sc * n - sc;
        let th = 7 * sc;
        let (w, h) = (tw + 2 * px, th + 2 * py);
        let x0 = (c.0 - w as f64 / 2.0).round() as i64;
        let y0 = (c.1 - h as f64 / 2.0).round() as i64 + sh.press;
        let a = sh.a;
        let fill = sh.fill;
        let lit = fill > 0.0;
        // where the colour has filled to, from the text's left
        let edge = (fill * (tw + 2) as f64).round() as i64 - 1;
        let flare = sh.flare;
        let flick = if theme == 0 && flare > 0.0 {
            0.75 + 0.25 * rnd(i as u64 * 31 + (t * 30.0) as u64, 7)
        } else {
            1.0
        };
        let pulse = 0.85 + 0.15 * self.pulse(t);
        // the plate's colours
        let (fill_c, fill_a, rim_c, rim_a, r) = match theme {
            1 => {
                let tile = DISCO[i];
                if lit {
                    let k = (0.8 + 0.2 * pulse) * (1.0 + 0.25 * flare);
                    (scale(tile, k * 0.95), a * 0.96, mix(tile, WHITE, 0.65), a, 2.5)
                } else {
                    let dim = mix(pl.plate, tile, 0.22);
                    (dim, a * pl.plate_a, mix(pl.plate, tile, 0.6), a * pl.rim_a, 2.5)
                }
            }
            2 => {
                if lit {
                    let rim = if big { pl.big_rim } else { pl.lit_rim };
                    (pl.lit_plate, a, scale(rim, 1.0 + 0.3 * flare), a, 1.5)
                } else {
                    (pl.plate, a * pl.plate_a, pl.rim, a * pl.rim_a, 1.5)
                }
            }
            3 => {
                if lit {
                    let k = 1.0 + 0.15 * flare;
                    let col = if big { [255.0, 84.0, 172.0] } else { pl.lit_plate };
                    (scale(col, k), a, pl.lit_rim, a, h as f64 / 2.0)
                } else {
                    (pl.plate, a * pl.plate_a, pl.rim, a * pl.rim_a, h as f64 / 2.0)
                }
            }
            _ => {
                if lit {
                    let rim = if big { pl.big_rim } else { pl.lit_rim };
                    let k = (1.0 + 0.3 * flare) * flick;
                    (pl.lit_plate, a * 0.92, scale(rim, k), a, 1.5)
                } else {
                    (pl.plate, a * pl.plate_a, pl.rim, a * pl.rim_a, 1.5)
                }
            }
        };
        // the tile's edge under it (it lies on the floor), lighter on a dark floor
        let side = if dark > 0.5 {
            [70.0, 60.0, 90.0]
        } else {
            [8.0, 4.0, 16.0]
        };
        plate(arr, x0, y0 + 2, w, h, r, |_, _| (side, a * 0.55), (side, a * 0.55), 1);
        let mirror = theme == 1 && big && lit;
        let retro = theme == 2;
        plate(
            arr,
            x0,
            y0,
            w,
            h,
            r,
            |x, y| {
                if retro {
                    // the 80s: a sunset with the sun's stripes in its lower half once lit; scanlines before
                    let u = y as f64 / (h - 1).max(1) as f64;
                    if lit {
                        let stripe = u > 0.5 && y % 3 == 0;
                        let col = scale(sunset(u), 1.0 + 0.2 * flare);
                        return (if stripe { mix(col, [44.0, 8.0, 80.0], 0.65) } else { col }, a);
                    }
                    let line = y % 2 == 0;
                    return (
                        if line {
                            mix(fill_c, [90.0, 40.0, 140.0], 0.35)
                        } else {
                            fill_c
                        },
                        fill_a,
                    );
                }
                if mirror {
                    // the big disco word is a mirror ball's facets, gold
                    let cell = ((x / 3) + (y / 3)) % 2 == 0;
                    let glint = rnd(((x / 3) * 17 + (y / 3) * 5) as u64 + (t * 8.0) as u64 * 131, 3) > 0.9;
                    let base = if cell {
                        [255.0, 214.0, 110.0]
                    } else {
                        [196.0, 140.0, 50.0]
                    };
                    (if glint { WHITE } else { base }, a)
                } else {
                    (fill_c, fill_a)
                }
            },
            (rim_c, rim_a),
            1,
        );
        // the 80s: a cyan line inside the lit frame; bubblegum: a shine on the pill's top left
        if lit && theme == 2 && big {
            let cyan = [120.0, 244.0, 255.0];
            for x in 3..w - 3 {
                put(arr, x0 + x, y0 + 2, cyan, a * 0.9);
                put(arr, x0 + x, y0 + h - 3, cyan, a * 0.9);
            }
            for y in 3..h - 3 {
                put(arr, x0 + 2, y0 + y, cyan, a * 0.9);
                put(arr, x0 + w - 3, y0 + y, cyan, a * 0.9);
            }
        }
        if theme == 3 {
            let shine = if lit { 0.85 } else { 0.6 };
            let r0 = h as f64 / 2.0;
            for x in (r0 as i64)..(r0 as i64 + (w / 4).max(3)) {
                put(arr, x0 + x, y0 + 2, WHITE, a * shine);
            }
            put(arr, x0 + r0 as i64 - 2, y0 + 3, WHITE, a * shine);
            put(arr, x0 + r0 as i64 - 3, y0 + 4, WHITE, a * shine);
        }
        // the letters: the sung part filled with the lit colours, the rest in the plate's own
        let ink_lit = if big { pl.big_ink } else { pl.lit_ink };
        let out_lit = if big { pl.big_out } else { pl.lit_out };
        let grad = |cols: &[V3; 3], row: usize| {
            let u = row as f64 / 6.0;
            if u < 0.5 {
                mix(cols[0], cols[1], u * 2.0)
            } else {
                mix(cols[1], cols[2], u * 2.0 - 1.0)
            }
        };
        let k_lit = (1.0 + 0.2 * flare) * flick;
        let ink = |x: i64, row: usize| {
            if x <= edge && theme == 2 {
                (scale(CHROME[row.min(6)], k_lit), a)
            } else if x <= edge {
                (scale(grad(&ink_lit, row), k_lit), a)
            } else {
                (grad(&pl.ink, row), a * pl.ink_a)
            }
        };
        let out = if lit { Some((out_lit, a * 0.9 * flick)) } else { None };
        text(arr, s, x0 + px, y0 + py, sc, ink, out);
    }

    /// The beat's pulse at `t` (1 on a beat, falling off).
    fn pulse(&self, t: f64) -> f64 {
        let b = self.lab.beat.max(1e-6);
        let u = (t / b).fract();
        (1.0 - u * 3.0).max(0.0)
    }

    /// After the balls: what lit words give off (sparks, glints, digital embers, bubbles), the notes it sings, the
    /// slam's burst, and the glow of the lit words.
    pub(super) fn lab_over(
        &self,
        p: &PictureCtx,
        f: &FrameCtx<'_>,
        fr: &mut Frame,
        arr: &mut Img<f32>,
        depth: &mut Img<f32>,
    ) {
        let lab = &self.lab;
        doowop::over(&lab.doo, p, self.k, f, fr, arr, depth);
        steps::over(&lab.steps, p, self.k, f, fr, arr, depth);
        quake::over(&lab.quake, p, self.k, f, fr, arr, depth);
        let t = f.t;
        let pl = pal(lab.theme);
        let theme = lab.theme;
        let beat = lab.beat.max(0.2);
        for (n, line) in lab.shown(t) {
            for (i, w) in line.words.iter().enumerate() {
                let Some(sh) = show(lab, line, n, i, t) else {
                    continue;
                };
                if sh.fill <= 0.0 {
                    continue;
                }
                let big = i == WORDS - 1;
                let (hu, hd) = foot(&w.text, big);
                let tl = w.lit.unwrap_or(t);
                let seed = (n as u64) * 101 + i as u64 * 13 + 7;
                let at0 = vfx::at(f.cam, w.at[0], w.at[1], 0.0);
                // the glow of a lit word
                let gcol = match theme {
                    1 => DISCO[i],
                    _ if big => pl.big_glow,
                    _ => pl.glow,
                };
                let gr = (hu * 2.0 + 0.4) * at0.ppu * 0.55;
                fr.glow(
                    at0.s.0,
                    at0.s.1,
                    gr,
                    gcol,
                    sh.a * (0.22 + 0.25 * sh.flare) * if big { 1.5 } else { 1.0 },
                );
                // what it gives off, a few at a time, each from its own moment
                let per = match theme {
                    3 => 0.6 * beat,
                    1 => 0.3 * beat,
                    _ => 0.18 * beat,
                };
                let life = match theme {
                    3 => 1.1,
                    1 => 0.35,
                    _ => 0.5,
                };
                let first = ((t - tl - life) / per).floor().max(0.0) as i64;
                let last = ((t - tl) / per).floor() as i64;
                for m in first..=last {
                    let ts = tl + m as f64 * per + rnd(seed + m as u64, 1) * per * 0.5;
                    let age = t - ts;
                    if !(0.0..life).contains(&age) {
                        continue;
                    }
                    let u = age / life;
                    let s0 = seed * 7 + m as u64 * 3;
                    let off = [(rnd(s0, 2) * 2.0 - 1.0) * hu, (rnd(s0, 3) * 2.0 - 1.0) * hd];
                    let base = [
                        w.at[0] + U[0] * off[0] + D[0] * off[1],
                        w.at[1] + U[1] * off[0] + D[1] * off[1],
                    ];
                    let k = sh.a * (1.0 + 0.6 * sh.flare);
                    match theme {
                        // disco: a mirror-ball glint, a four-point star that twinkles
                        1 => {
                            let q = vfx::at(f.cam, base[0], base[1], 0.08 + 0.3 * rnd(s0, 4));
                            let tw = dmath::sin(dmath::PI * u);
                            let len = (1.0 + 3.0 * tw).round();
                            for d in 0..=(len as i64) {
                                let v = k * tw * (1.0 - d as f64 / (len + 1.0));
                                let dd = d as f64;
                                for p2 in [(dd, 0.0), (-dd, 0.0), (0.0, dd), (0.0, -dd)] {
                                    vfx::dot(arr, depth, (q.s.0 + p2.0, q.s.1 + p2.1), q.z, WHITE, v * 0.9);
                                }
                            }
                        }
                        // bubblegum: a bubble floats up, wobbling, and pops
                        3 => {
                            let y = 0.05 + 0.9 * u;
                            let wob = 0.06 * dmath::sin(TAU * (u * 2.0 + rnd(s0, 5)));
                            let q = vfx::at(f.cam, base[0] + wob * U[0], base[1] + wob * U[1], y);
                            let rad = (1.5 + 2.5 * rnd(s0, 6)) * (q.ppu / 36.0);
                            if u < 0.88 {
                                let steps_n = (rad * 7.0).ceil().max(8.0) as usize;
                                for sidx in 0..steps_n {
                                    let a2 = TAU * sidx as f64 / steps_n as f64;
                                    let pp = (q.s.0 + rad * dmath::cos(a2), q.s.1 + rad * dmath::sin(a2));
                                    vfx::pix(arr, depth, pp, q.z, pl.spark, k * 0.85);
                                }
                                vfx::pix(arr, depth, (q.s.0 - rad * 0.4, q.s.1 - rad * 0.45), q.z, WHITE, k);
                            } else {
                                // the pop: four drops flying apart
                                let v = (u - 0.88) / 0.12;
                                for dq in 0..4 {
                                    let a2 = TAU * dq as f64 / 4.0 + 0.6;
                                    let rr = rad * (1.0 + 1.5 * v);
                                    let pp = (q.s.0 + rr * dmath::cos(a2), q.s.1 + rr * dmath::sin(a2));
                                    vfx::pix(arr, depth, pp, q.z, WHITE, k * (1.0 - v));
                                }
                            }
                        }
                        // neon: sparks spat upward; 80s: square embers of cyan and pink
                        _ => {
                            let y = 0.04 + 0.75 * u - 0.3 * u * u;
                            let drift = (rnd(s0, 7) * 2.0 - 1.0) * 0.25 * u;
                            let q = vfx::at(f.cam, base[0] + drift * U[0], base[1] + drift * U[1], y);
                            let fade = (1.0 - u) * k;
                            if theme == 2 {
                                let col = if m % 2 == 0 { pl.spark } else { pl.glow };
                                for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                                    vfx::pix(arr, depth, (q.s.0 + dx, q.s.1 + dy), q.z, col, fade.min(1.0));
                                }
                            } else {
                                let tail = vfx::at(f.cam, base[0], base[1], (y - 0.12).max(0.0));
                                vfx::streak(arr, depth, tail.s, q.s, q.z, pl.spark, 0.9 * fade);
                                vfx::dot(arr, depth, q.s, q.z, WHITE, 0.8 * fade);
                            }
                        }
                    }
                }
            }
        }
        // the notes it sings, floating up off the ball as it lands
        let k = self.k;
        let st = &f.fs[k];
        for &(tl, _, _, i) in lab.lands.iter().filter(|l| l.0 <= t && t - l.0 < NOTE_LIFE) {
            let u = (t - tl) / NOTE_LIFE;
            let big = i == WORDS - 1;
            let side = if (i % 2) == 0 { 1.0 } else { -1.0 };
            let drift = side * (0.25 + 0.35 * u);
            let y = 2.0 * R + 0.15 + 0.7 * u;
            let base = st.p;
            let q = vfx::at(f.cam, base[0] + U[0] * drift, base[1] + U[1] * drift, y + st.lift * 0.6);
            let a = (1.0 - u) * ss(0.0, 0.08, u);
            let col = match theme {
                1 => DISCO[i],
                _ if big => pl.big_glow,
                _ => pl.glow,
            };
            let col = mix(col, WHITE, 0.35);
            let (rows, sc) = if big { (&NOTE2, 2.0) } else { (&NOTE1, 1.0) };
            sprite(
                arr,
                depth,
                rows,
                q.s.0 - 2.5 * sc,
                q.s.1 - 3.5 * sc,
                sc,
                q.z - 0.2,
                col,
                a,
            );
        }
        // the slam's burst
        for s in lab.slams.iter().filter(|s| s.t <= t && t - s.t < SLAM_LIFE) {
            let u = (t - s.t) / SLAM_LIFE;
            let c = vfx::at(f.cam, s.at[0], s.at[1], 0.05);
            fr.glow(c.s.0, c.s.1, c.ppu * (1.2 + 1.2 * u), pl.big_glow, 0.9 * (1.0 - u));
            let rays = 10;
            for r in 0..rays {
                let a0 = TAU * r as f64 / rays as f64 + 0.3;
                let (r0, r1) = (0.35 + 1.2 * u, 0.6 + (s.r + 0.4) * (1.0 - (1.0 - u) * (1.0 - u)));
                let dir = [dmath::cos(a0), dmath::sin(a0)];
                let a = vfx::at(f.cam, s.at[0] + dir[0] * r0, s.at[1] + dir[1] * r0, 0.08);
                let b = vfx::at(
                    f.cam,
                    s.at[0] + dir[0] * r1,
                    s.at[1] + dir[1] * r1,
                    0.08 + 0.25 * (1.0 - u),
                );
                let col = match theme {
                    1 => DISCO[r % WORDS],
                    2 => {
                        if r % 2 == 0 {
                            [80.0, 230.0, 255.0]
                        } else {
                            pl.glow
                        }
                    }
                    3 => {
                        if r % 2 == 0 {
                            WHITE
                        } else {
                            [255.0, 150.0, 210.0]
                        }
                    }
                    _ => {
                        if r % 2 == 0 {
                            pl.big_glow
                        } else {
                            pl.glow
                        }
                    }
                };
                vfx::streak(arr, depth, a.s, b.s, b.z, col, 1.3 * (1.0 - u));
            }
        }
        let _ = p;
    }
}

/// A word's footprint on the floor (the engine's `foot`): half width across the screen, half depth.
fn foot(word: &str, big: bool) -> (f64, f64) {
    let n = word.chars().count() as f64;
    if big {
        ((18.0 * n - 3.0 + 14.0) / 2.0 / 36.0, (21.0 + 10.0) / 2.0 / 30.6)
    } else {
        ((12.0 * n - 2.0 + 10.0) / 2.0 / 36.0, (14.0 + 8.0) / 2.0 / 30.6)
    }
}
