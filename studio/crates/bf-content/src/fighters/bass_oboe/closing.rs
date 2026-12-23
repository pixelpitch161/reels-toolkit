//! CLOSING TIME (`bf_sim::brain::boboe::closing`) in the picture: the instrument leaves the ball as the two hands of a
//! clock, on a dial on the canvas (`dial.rs`) with noon under the enemy. TICK and TOCK stand at the hand that ticks;
//! every touch sparks and dents the enemy; the clap squeezes it thin, throws it out sideways, sends the hour hand
//! whirling once round the dial, and leaves the hour line and its XII cut in the canvas for four bars. KCOT is the
//! clock knocked back. When it catches the beard, the beard is a taut line and the enemy comes back on it: BOINK.
//!
//! Where every hand is comes from the engine's `bo_hand` events; what is drawn on top of that (the shiver after a
//! jump, the smear in it) never leans into the enemy.

use std::f64::consts::PI;

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;

use super::clock::{self, Hand};
use super::dial::{self, Cut, Face};
use super::kit::{P2, Specials, mix, px, ss, xz};
use super::part::{Part, Pose, Tug};

// ------------------------------------------------------------------ the engine's numbers (keep in step)

/// The hands' lengths and half thickness, and seconds of the hour hand's whirl after a clean clap.
const LEN: [f64; 2] = [3.2, 2.3];
const HALF: [f64; 2] = [0.13, 0.24];
const WHIRL: f64 = 0.26;
/// `bo_hand`'s reasons that the picture tells apart.
const TICKS: i64 = 1;
const NOTCH: i64 = 2;
const TURNS: i64 = 3;
const CLAPS: i64 = 4;
const WHIRLS: i64 = 5;
const PUSH: i64 = 7;

// ------------------------------------------------------------------ the picture's

/// The height the hands turn at: the middle of the balls.
const HIGH: f64 = 0.6;
/// A jump's shiver: how far past its place the hand swings, and how fast that dies.
const SHIVER: f64 = 4.0 * PI / 180.0;
const SHIVER_T: f64 = 0.07;
/// Before a jump the hand draws back, away from the enemy: by how much, for how long; more before the clap, which then
/// lands on the beat and bites for a moment: the engine's hands only start to meet there.
const BACK: f64 = 4.0 * PI / 180.0;
const BACK_T: f64 = 0.1;
const WIND: f64 = 11.0 * PI / 180.0;
const WIND_T: f64 = 0.2;
const SLAM: f64 = 0.066;
const HOLD: f64 = 0.035;
/// Seconds: the instrument going home into the ball, the crook seating in the body, a touch's sparks, a dent.
const HOME: f64 = 0.12;
const SEAT: f64 = 0.14;
/// Seconds the winner's hands stand after the K.O.
const LAST: f64 = 0.15;
/// How thin the clap squeezes the enemy.
const BITE: f64 = 0.55;
const SPARK: f64 = 0.17;
const DENT: f64 = 0.14;
/// Seconds a cut hour line lasts (it fades over the last quarter), and how many there are at once.
const CUT: f64 = 6.7;
const CUTS: usize = 4;

const PALE_GOLD: V3 = [250.0, 226.0, 150.0];
const SILVER: V3 = [214.0, 226.0, 250.0];
const WHITE: V3 = [255.0, 255.0, 255.0];
const RED: V3 = [255.0, 120.0, 104.0];
const CREAM: V3 = [255.0, 244.0, 214.0];
const NIGHT: V3 = [14.0, 13.0, 46.0];

/// One move of a hand.
#[derive(Clone, Copy, Debug)]
struct Move {
    t: f64,
    from: f64,
    to: f64,
    secs: f64,
    why: i64,
}

/// One touch: when, which hand, where.
#[derive(Clone, Copy, Debug)]
struct Touch {
    t: f64,
    hand: usize,
    at: [f64; 2],
}

/// The clap: when, whether clean, the enemy there and its way out, whether its beard is caught.
#[derive(Clone, Copy, Debug)]
struct Shut {
    t: f64,
    clean: bool,
    foe: [f64; 2],
    way: [f64; 2],
    caught: bool,
    /// The hands' bearings as they bite into the enemy.
    grip: [f64; 2],
    /// Where its word stands.
    word: [f64; 2],
}

/// The caught beard: when it is taut and until when, where the enemy hangs, where the beard is caught.
#[derive(Clone, Copy, Debug)]
struct Taut {
    t: f64,
    secs: f64,
    foe: [f64; 2],
    at: [f64; 2],
}

/// One loop of the clock, from the hands' opening to when they go home or part again.
#[derive(Clone, Debug)]
struct Loop {
    t0: f64,
    /// Whether the hands came out of the ball (or parted from the last clap).
    out: bool,
    /// Noon's bearing from each moment on, and the minute hand's side of it.
    noon: Vec<(f64, f64)>,
    side: f64,
    hands: [Vec<Move>; 2],
    /// The ticks: when, TICK or TOCK, which hand.
    ticks: Vec<(f64, i64, usize)>,
    touches: Vec<Touch>,
    pin: Option<f64>,
    shut: Option<Shut>,
    taut: Option<Taut>,
    /// When it comes back into the hands, where, and its way off.
    boink: Option<(f64, [f64; 2], [f64; 2])>,
    /// When a knock broke it, and where that word stands.
    kcot: Option<(f64, [f64; 2])>,
    /// Its end, and whether the hands went home (0) or a special took the instrument (1).
    end: f64,
    fold: Option<i64>,
}

/// The clock's loops, read off the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Closing {
    k: usize,
    /// When the fight starts, when it is decided, and when nothing of it is on the picture any more.
    t_fight: f64,
    t_ko: f64,
    t_end: f64,
    loops: Vec<Loop>,
    /// The hour lines: when, from where, noon.
    cuts: Vec<(f64, [f64; 2], f64)>,
    /// Its words, its marks and the dial make room for these.
    specials: Specials,
}

/// An angle within a half turn either way.
fn wrap(a: f64) -> f64 {
    (a + PI).rem_euclid(2.0 * PI) - PI
}

/// Where a big word stands round our ball at `own`: as low on the picture as it can, for the numbers rise; clear of the
/// enemy at `foe`, of its way out and of the numbers on it (they stand above it, on the side away from us).
fn place(own: [f64; 2], foe: [f64; 2], way: [f64; 2]) -> [f64; 2] {
    let number = [foe[0] + 1.3 * (foe[0] - own[0]).signum(), foe[1] - 1.3];
    let off = [foe[0] + 1.6 * way[0], foe[1] + 1.6 * way[1]];
    let last = [off[0] + 0.5 * (off[0] - own[0]).signum(), off[1] - 1.3];
    let clear = |q: [f64; 2], c: [f64; 2], w: f64, h: f64| {
        let far = ((q[0] - c[0]).abs() / w).max((q[1] - c[1]).abs() / h);
        2.5 * (1.0 - far).max(0.0)
    };
    let score = |q: [f64; 2]| {
        let edge = 2.0 * (q[0].abs() - 2.6).max(0.0);
        0.4 * q[1]
            - edge
            - clear(q, foe, 1.9, 1.3)
            - clear(q, off, 1.9, 1.3)
            - clear(q, number, 2.6, 1.6)
            - clear(q, last, 2.6, 1.3)
    };
    let at = |i: i32| {
        let a = f64::from(i) * PI / 12.0;
        [own[0] + 2.3 * dmath::cos(a), own[1] + 1.8 * dmath::sin(a)]
    };
    (1..24)
        .map(at)
        .fold(at(0), |best, q| if score(q) > score(best) { q } else { best })
}

impl Loop {
    /// Hand `h`'s bearing at `t` as the engine has it, and the last jump that took it there.
    fn bearing(&self, h: usize, t: f64) -> Option<(f64, Move)> {
        let moves = &self.hands[h];
        let i = moves.iter().rposition(|m| m.t <= t)?;
        let m = moves[i];
        let mut a = if m.secs > 0.0 {
            let u = ((t - m.t) / m.secs).clamp(0.0, 1.0);
            let e = if m.why == WHIRLS {
                1.0 - (1.0 - u) * (1.0 - u)
            } else {
                u * u * (3.0 - 2.0 * u)
            };
            m.from + (m.to - m.from) * e
        } else {
            m.to
        };
        // pushed step by step: smooth between the steps
        if m.why == PUSH
            && let Some(n) = moves.get(i + 1)
            && n.why == PUSH
            && n.t - m.t < 0.1
        {
            a += wrap(n.to - m.to) * (t - m.t) / (n.t - m.t);
        }
        let jump = moves[..=i].iter().rev().find(|m| m.why != PUSH && m.why != NOTCH);
        Some((a, *jump.unwrap_or(&moves[0])))
    }

    /// Noon's bearing at `t`.
    fn noon(&self, t: f64) -> f64 {
        let i = self.noon.iter().rposition(|n| n.0 <= t).unwrap_or(0);
        let now = self.noon[i];
        if i == 0 {
            return now.1;
        }
        // the dial jumps round with the hands
        let was = self.noon[i - 1].1;
        was + wrap(now.1 - was) * ss(0.0, 0.08, t - now.0)
    }

    /// Which way out from noon hand `h` is: 1 or -1.
    fn outward(&self, h: usize) -> f64 {
        if h == 0 { self.side } else { -self.side }
    }

    /// Hand `h`'s bearing at `t` with the weight the picture gives it, and its last jump: it draws back before a jump,
    /// shivers after it, and slams on the enemy on the beat of the clap.
    fn swung(&self, h: usize, t: f64) -> Option<(f64, Move)> {
        let (mut a, jump) = self.bearing(h, t)?;
        let out = self.outward(h);
        if let Some(s) = self.shut {
            let tau = t - s.t;
            if tau < 0.0 && tau > -WIND_T {
                a += out * WIND * ss(-WIND_T, -SLAM, tau);
                if s.clean && tau > -SLAM {
                    let u = 1.0 + tau / SLAM;
                    a += wrap(s.grip[h] - a) * u * u;
                }
                return Some((a, jump));
            }
            if s.clean && matches!(jump.why, CLAPS | WHIRLS) && t < jump.t + jump.secs {
                // they bite for a moment, then meet; or the hour hand goes the long way round from there
                let u = ((tau - HOLD) / (jump.secs - HOLD)).clamp(0.0, 1.0);
                let from = jump.from + wrap(s.grip[h] - jump.from);
                a = from + (jump.to - from) * u * (2.0 - u);
                return Some((a, jump));
            }
        }
        let ticks = |m: &&Move| matches!(m.why, TICKS | TURNS) && m.t > t && m.t - t < BACK_T;
        if let Some(m) = self.hands[h].iter().find(ticks) {
            a += out * BACK * ss(-BACK_T, -0.02, t - m.t);
        }
        let since = t - jump.t - jump.secs;
        if since > 0.0 && jump.why != WHIRLS && self.shut.is_none_or(|s| t < s.t) {
            let swing = dmath::exp(-since / SHIVER_T) * dmath::sin(2.0 * PI * since / 0.15).abs();
            a += out * SHIVER * swing;
        }
        if let Some((tb, ..)) = self.boink
            && t >= tb
        {
            let tau = t - tb;
            a += 0.105 * dmath::exp(-tau / 0.11) * dmath::sin(2.0 * PI * tau / 0.13);
        }
        Some((a, jump))
    }

    /// Hand `h` as it is drawn at `t`, hinged at `hub`.
    fn hand(&self, h: usize, t: f64, hub: [f64; 2]) -> Option<Hand> {
        let (a, jump) = self.swung(h, t)?;
        let before = self.swung(h, t - 1.0 / 30.0).map_or(a, |b| b.0);
        let whirls = jump.why == WHIRLS && t < jump.t + jump.secs;
        Some(Hand {
            hinge: [hub[0], hub[1], HIGH],
            bearing: a,
            lift: if whirls {
                0.7 * dmath::sin(PI * (t - jump.t) / jump.secs)
            } else {
                0.0
            },
            glint: (0.0..0.3).contains(&(t - jump.t)).then_some((t - jump.t) / 0.3),
            smear: ((a - before).abs() > 0.12).then_some(before),
        })
    }

    /// When both hands are one instrument again.
    fn one(&self) -> Option<f64> {
        self.shut.map(|s| s.t + if s.clean { WHIRL } else { 0.08 })
    }

    /// When it goes home: once the loop is over and the hands have met.
    fn home(&self) -> f64 {
        self.one().map_or(self.end, |t| t.max(self.end))
    }

    /// Until when the instrument is out of the ball. A special's own picture takes it over once the hands have met.
    fn until(&self) -> f64 {
        match self.fold {
            Some(0) => self.home() + HOME,
            Some(_) => self.home(),
            None => self.end,
        }
    }

    /// The size the instrument is drawn at: it grows out of the ball and shrinks back into it.
    fn size(&self, t: f64) -> f64 {
        let out = if self.out { ss(-0.03, 0.08, t - self.t0) } else { 1.0 };
        0.12 + 0.88 * out.min(1.0 - ss(0.0, HOME, t - self.home()))
    }
}

impl Closing {
    /// The loop under way at `t` (its hands are out, or going home).
    fn now(&self, t: f64) -> Option<&Loop> {
        let l = self.loops.iter().rev().find(|l| l.t0 <= t)?;
        (t < l.until()).then_some(l)
    }

    /// The last loop begun by `t`.
    fn last(&self, t: f64) -> Option<&Loop> {
        self.loops.iter().rev().find(|l| l.t0 <= t)
    }

    /// How much of what lies on the canvas is left: it goes with the fight.
    fn over(&self, t: f64) -> f64 {
        1.0 - ss(self.t_ko, self.t_end - 0.03, t)
    }

    fn face(&self, t: f64, hub: [f64; 2]) -> Option<Face> {
        let first = self.loops.first()?;
        let l = self.last(t).unwrap_or(first);
        // it lies there faint between the loops and fades in as the fight starts
        let rest = 0.55;
        let show = if t < l.t0 {
            rest * ss(0.0, 0.5, t - self.t_fight)
        } else if t < l.until() {
            rest + (1.0 - rest) * ss(0.0, 0.08, t - l.t0)
        } else {
            rest + (1.0 - rest) * (1.0 - ss(0.0, 0.3, t - l.until()))
        };
        let numerals = if t < l.t0 {
            0.0
        } else {
            1.0 - ss(0.0, 0.25, t - l.until())
        };
        // it goes for a special, and with the fight
        let over = self.over(t).min(self.specials.clear(t));
        if over <= 0.0 {
            return None;
        }
        let ends = |h: usize| l.bearing(h, t.max(l.t0)).map_or(l.noon(t), |b| b.0);
        let open = t >= l.t0 && l.shut.is_none_or(|s| t < s.t) && l.kcot.is_none_or(|q| t < q.0) && t < l.end;
        // the slice flares at every tick
        let flare = l
            .ticks
            .iter()
            .map(|k| k.0)
            .chain([l.t0])
            .filter(|&k| t >= k)
            .map(|k| dmath::exp(-(t - k) / 0.12))
            .fold(0.0, f64::max);
        Some(Face {
            hub,
            noon: l.noon(t),
            show: show * over,
            numerals: numerals * over,
            hands: [ends(0), ends(1)],
            slice: if open { 0.22 + 0.5 * flare } else { 0.0 },
        })
    }

    /// The enemy's dent at `t`: how much thinner it is along the way `n`, and longer across it.
    fn dent(&self, t: f64) -> Option<([f64; 2], f64)> {
        let l = self.last(t)?;
        if let Some((tb, _, way)) = l.boink
            && t >= tb
        {
            let tau = t - tb;
            let bounce = 0.42 * dmath::exp(-tau / 0.12) * dmath::cos(2.0 * PI * tau / 0.3);
            return (tau < 0.5).then_some((way, bounce));
        }
        if let Some(q) = l.taut
            && t >= q.t
        {
            // hanging on its beard, pulled long and trembling; then on its way back
            let way = [q.foe[0] - q.at[0], q.foe[1] - q.at[1]];
            let n = dmath::hypot(way[0], way[1]).max(1e-6);
            let tremble = 0.03 * dmath::sin(2.0 * PI * 23.0 * t);
            return Some(([way[0] / n, way[1] / n], -0.2 + tremble));
        }
        if let Some(s) = l.shut
            && s.clean
            && t >= s.t
        {
            let tau = t - s.t;
            let a = l.noon(s.t);
            let across = [-dmath::sin(a), dmath::cos(a)];
            if tau < 0.07 {
                return Some((across, 1.0 - BITE));
            }
            // out like a pip: long the way it flies
            let k = -0.26 * dmath::exp(-(tau - 0.07) / 0.16);
            return (tau < 0.6 && !s.caught).then_some((s.way, k));
        }
        if let Some(tp) = l.pin
            && t >= tp
            && t < l.end
            && l.shut.is_none_or(|s| t < s.t)
        {
            let a = l.noon(t);
            let tremble = 0.05 * dmath::sin(2.0 * PI * 14.0 * (t - tp));
            return Some(([-dmath::sin(a), dmath::cos(a)], 0.1 + tremble));
        }
        let q = l.touches.iter().rev().find(|q| q.t <= t)?;
        let tau = t - q.t;
        let a = l.bearing(q.hand, q.t)?.0;
        (tau < DENT).then_some(([-dmath::sin(a), dmath::cos(a)], 0.26 * (1.0 - tau / DENT)))
    }
}

/// A word on the picture.
#[derive(Clone, Copy, Debug)]
struct Word {
    s: &'static str,
    /// Its middle, and how many pixels a dot of its letters is.
    c: P2,
    sc: i64,
    /// Its colours from the top down.
    ink: [V3; 2],
    /// How much of it is left: it is eaten away from below.
    left: f64,
    /// Whether it is written as in a mirror.
    mirror: bool,
}

impl Word {
    fn new(s: &'static str, c: P2, sc: i64, ink: [V3; 2]) -> Self {
        Self {
            s,
            c,
            sc,
            ink,
            left: 1.0,
            mirror: false,
        }
    }

    /// Draws it, all of it inside the frame.
    fn draw(&self, arr: &mut Img<f32>) {
        let Self {
            s,
            c,
            sc,
            ink,
            left,
            mirror,
        } = *self;
        let n = s.chars().count() as i64;
        let (w, h) = ((6 * n - 1) * sc, 7 * sc);
        let (hw, hh) = (w as f64 / 2.0 + 2.0, h as f64 / 2.0 + 2.0);
        let x0 = (c.0.clamp(hw, W as f64 - hw) - w as f64 / 2.0).round() as i64;
        let y0 = (c.1.clamp(hh, H as f64 - hh) - h as f64 / 2.0).round() as i64;
        let rows = (left.clamp(0.0, 1.0) * 7.0).ceil() as i64;
        let mut cells = Vec::new();
        for (i, ch) in s.chars().enumerate() {
            let Some(g) = font::glyph(ch) else {
                continue;
            };
            for gy in 0..rows {
                for gx in 0..5 {
                    if g[gy as usize][gx as usize] {
                        let x = i as i64 * 6 + gx;
                        let x = if mirror { 6 * n - 2 - x } else { x };
                        cells.push((x0 + x * sc, y0 + gy * sc, gy));
                    }
                }
            }
        }
        for &(x, y, _) in &cells {
            for dy in -1..=sc + 1 {
                for dx in -1..=sc {
                    dot(arr, ((x + dx) as f64, (y + dy) as f64), NIGHT);
                }
            }
        }
        for &(x, y, gy) in &cells {
            for dy in 0..sc {
                for dx in 0..sc {
                    dot(
                        arr,
                        ((x + dx) as f64, (y + dy) as f64),
                        mix(ink[0], ink[1], gy as f64 / 6.0),
                    );
                }
            }
        }
    }
}

/// One pixel at `p`.
fn dot(arr: &mut Img<f32>, p: P2, col: V3) {
    if p.0 >= 0.0 && p.1 >= 0.0 && p.0 < W as f64 && p.1 < H as f64 {
        let at = arr.at(p.0 as usize, p.1 as usize);
        arr.data[at..at + 3].copy_from_slice(&col.map(|v| v as f32));
    }
}

/// A touch's sparks at `c`, `u` of their life gone: a four-point star that shrinks and `n` splinters that fly on.
fn sparks(arr: &mut Img<f32>, c: P2, u: f64, size: f64, n: usize, col: V3, turn: f64) {
    let arm = (size * (1.0 - u) * (1.0 - u)).round() as i64;
    for i in -arm..=arm {
        let i = i as f64;
        dot(arr, (c.0 + i, c.1), WHITE);
        dot(arr, (c.0, c.1 + i), WHITE);
    }
    let core = arm / 3;
    for dy in -core..=core {
        for dx in -core..=core {
            if dx.abs() + dy.abs() <= core {
                dot(arr, (c.0 + dx as f64, c.1 + dy as f64), WHITE);
            }
        }
    }
    for i in 0..n {
        let a = turn + 2.0 * PI * i as f64 / n as f64;
        let r = size * (0.5 + 1.5 * (1.0 - (1.0 - u) * (1.0 - u)));
        let long = (3.0 * (1.0 - u)).ceil() as i64;
        for j in 0..long {
            let r = r - j as f64;
            let p = (c.0 + r * dmath::cos(a), c.1 + 0.8 * r * dmath::sin(a));
            dot(arr, p, if j == 0 { WHITE } else { col });
        }
    }
}

/// What `draw` puts on the picture, shrunk to `s` of its size about `c`.
pub(super) fn grown(arr: &mut Img<f32>, c: P2, s: f64, draw: impl Fn(&mut Img<f32>)) {
    if s >= 0.999 {
        draw(arr);
        return;
    }
    let mut big = arr.clone();
    draw(&mut big);
    let was = arr.clone();
    for y in 0..H {
        for x in 0..W {
            let from = (
                (c.0 + (x as f64 - c.0) / s).round(),
                (c.1 + (y as f64 - c.1) / s).round(),
            );
            if from.0 < 0.0 || from.1 < 0.0 || from.0 >= W as f64 || from.1 >= H as f64 {
                continue;
            }
            let at = was.at(from.0 as usize, from.1 as usize);
            if big.data[at..at + 3] != was.data[at..at + 3] {
                let to = arr.at(x, y);
                arr.data[to..to + 3].copy_from_slice(&big.data[at..at + 3]);
            }
        }
    }
}

/// The empty ball's face: a silver hub and twelve pale gold hours round the glass, the longest at noon.
pub(super) fn hub(arr: &mut Img<f32>, cam: &Cam, at: [f64; 2], y: f64, noon: f64) {
    let (c, _) = px(cam, at[0], at[1], y);
    let (rim, _) = px(cam, at[0] + 0.48, at[1], y);
    let r = rim.0 - c.0;
    for i in 0..12 {
        let a = noon + f64::from(i) * PI / 6.0;
        let long = if i == 0 {
            6
        } else if i % 3 == 0 {
            4
        } else {
            2
        };
        for j in 0..long {
            let r = r - f64::from(j);
            dot(arr, (c.0 + r * dmath::cos(a), c.1 + r * dmath::sin(a)), PALE_GOLD);
        }
    }
    for dy in -5..=5_i32 {
        for dx in -5..=5_i32 {
            let d = f64::from(dx * dx + dy * dy).sqrt();
            let col = if d > 5.2 {
                continue;
            } else if d > 4.2 {
                NIGHT
            } else {
                // lit from the upper left
                let v = 0.5 - f64::from(dx + dy) / 11.0;
                if d < 1.2 {
                    [34.0, 40.0, 70.0]
                } else if v > 0.75 {
                    WHITE
                } else if v > 0.4 {
                    SILVER
                } else {
                    [120.0, 138.0, 184.0]
                }
            };
            dot(arr, (c.0 + f64::from(dx), c.1 + f64::from(dy)), col);
        }
    }
}

/// The items' numbers.
const MINUTE: u32 = 0;
const HOUR: u32 = 1;
const WHOLE: u32 = 2;
const HUB: u32 = 3;
const SPARKS: u32 = 4;
const WORDS: u32 = 5;

impl Part for Closing {
    fn read(&mut self, p: &PictureCtx, k: usize) {
        self.k = k;
        self.t_fight = p.show.grid.t_fight;
        (self.t_ko, self.t_end) = (p.t_ko, p.t_hs);
        self.specials = Specials::read(p, k);
        self.loops.clear();
        self.cuts.clear();
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            let t = e.t;
            let at = |i: usize| [e.f(i), e.f(i + 1)];
            if e.kind == "bo_open" {
                if let Some(l) = self.loops.last_mut() {
                    l.end = l.end.min(t);
                }
                self.loops.push(Loop {
                    t0: t,
                    out: e.i(5) != 0,
                    noon: vec![(t, e.f(3))],
                    side: e.i(4) as f64,
                    hands: [Vec::new(), Vec::new()],
                    ticks: Vec::new(),
                    touches: Vec::new(),
                    pin: None,
                    shut: None,
                    taut: None,
                    boink: None,
                    kcot: None,
                    end: f64::INFINITY,
                    fold: None,
                });
                continue;
            }
            let Some(l) = self.loops.last_mut() else {
                continue;
            };
            match e.kind.as_str() {
                "bo_hand" => l.hands[usize::from(e.i(3) != 0)].push(Move {
                    t,
                    from: e.f(4),
                    to: e.f(5),
                    secs: e.f(6),
                    why: e.i(7),
                }),
                "bo_tick" => l.ticks.push((t, e.i(3), usize::from(e.i(4) != 0))),
                "bo_touch" => l.touches.push(Touch {
                    t,
                    hand: usize::from(e.i(3) != 0),
                    at: xz(at(5)),
                }),
                "bo_pin" => l.pin = Some(t),
                "bo_turn" => l.noon.push((t, e.f(3))),
                "bo_shut" => {
                    let (foe, own) = (xz(at(5)), xz(p.fighter(k, t).p));
                    let q = [foe[0] - own[0], foe[1] - own[1]];
                    let d = dmath::hypot(q[0], q[1]).max(0.6);
                    let grip = |h: usize| {
                        let wide = dmath::asin(((0.6 * BITE + HALF[h]) / d).min(1.0));
                        dmath::atan2(q[1], q[0]) + l.outward(h) * wide
                    };
                    l.shut = Some(Shut {
                        t,
                        clean: e.i(3) != 0,
                        grip: [grip(0), grip(1)],
                        word: place(own, foe, xz(at(7))),
                        foe,
                        way: xz(at(7)),
                        caught: e.i(10) != 0,
                    });
                }
                "bo_taut" => {
                    l.taut = Some(Taut {
                        t,
                        secs: e.f(5),
                        foe: xz(at(3)),
                        at: xz(at(6)),
                    });
                }
                "bo_boink" => l.boink = Some((t, xz(at(3)), xz(at(5)))),
                "bo_kcot" => {
                    let foe = xz(p.fighter(1 - k, t).p);
                    l.kcot = Some((t, place(xz(at(3)), foe, [0.0; 2])));
                }
                "bo_fold" => {
                    l.end = t;
                    l.fold = Some(e.i(3));
                }
                _ => {}
            }
        }
        // the fight ends in the middle of one: the winner's hands go home, the loser's are gone with its ball
        let lost = p.rec.events.iter().any(|e| e.kind == "ko" && e.who() == Some(k));
        if let Some(l) = self.loops.last_mut().filter(|l| l.end > p.t_ko) {
            l.end = p.t_ko + if lost { 0.0 } else { LAST };
            l.fold = Some(i64::from(lost));
        }
        for l in &self.loops {
            if let Some(s) = l.shut.filter(|s| s.clean) {
                self.cuts.push((s.t, p.fighter(k, s.t).p, l.noon(s.t)));
            }
        }
    }

    fn foe(&self, t: f64) -> Option<Pose> {
        let (n, k) = self.dent(t)?;
        // thinner along `n`, as much wider across it
        let along = |c: f64| 1.0 - k * c * c + 0.6 * k * (1.0 - c * c);
        Some(Pose {
            sx: along(n[0]),
            sy: along(n[1]),
            ..Pose::default()
        })
    }

    fn own(&self, t: f64) -> Option<Pose> {
        // it crouches before the hands spring out
        if let Some(l) = self.loops.iter().find(|l| l.t0 > t)
            && l.out
            && l.t0 - t < 0.13
        {
            let k = 0.12 * ss(-0.13, -0.03, t - l.t0);
            return Some(Pose {
                sx: 1.0 + k,
                sy: 1.0 - k,
                ..Pose::default()
            });
        }
        let l = self.now(t)?;
        let hit = |t0: f64, k: f64| {
            let tau = t - t0;
            (0.0..0.35)
                .contains(&tau)
                .then(|| k * dmath::exp(-tau / 0.09) * dmath::cos(2.0 * PI * tau / 0.18))
        };
        let k = l
            .kcot
            .and_then(|q| hit(q.0, 0.22))
            .or_else(|| l.shut.filter(|s| s.clean).and_then(|s| hit(s.t, 0.12)))
            .or_else(|| hit(l.t0, -0.1))?;
        Some(Pose {
            sx: 1.0 + k,
            sy: 1.0 - k,
            ..Pose::default()
        })
    }

    fn beard(&self, t: f64) -> Option<Tug> {
        let l = self.last(t)?;
        let s = l.shut.filter(|s| s.caught && t >= s.t)?;
        let q = l.taut?;
        let until = l.boink.map_or(q.t + q.secs + 0.2, |b| b.0);
        if t >= until {
            return None;
        }
        let [x, z] = super::kit::ring(q.at[0], q.at[1]);
        Some(Tug {
            pin: Some([x, z, HIGH]),
            taut: ss(s.t, q.t, t),
            ..Tug::default()
        })
    }

    fn out(&self, t: f64) -> bool {
        self.now(t).is_some()
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bo_shut" if e.i(3) != 0 => Some(1.1),
            "bo_boink" => Some(0.9),
            "bo_kcot" => Some(0.7),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        // the beard goes taut with the enemy against a rope
        let near = |v: f64| v.abs() > 2.25;
        (e.kind == "bo_taut" && (near(e.f(3)) || near(e.f(4)))).then_some(0.7)
    }

    fn light(&self, _p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
        if let Some(f) = self.face(c.t, c.fs[self.k].p) {
            dial::light(&f, ic, c);
        }
    }

    fn paint(&self, p: &PictureCtx, col: &mut [V3], _ic: &[V3], c: &CanvasCtx<'_>) {
        let cuts: Vec<Cut> = self
            .cuts
            .iter()
            .rev()
            .filter(|q| q.0 <= c.t)
            .take(CUTS)
            .map(|&(t, hub, noon)| Cut {
                hub,
                noon,
                left: (1.0 - ss(0.75 * CUT, CUT, c.t - t))
                    .min(self.over(c.t))
                    .min(self.specials.leave(t, c.t)),
            })
            .filter(|q| q.left > 0.0)
            .collect();
        let face = self.face(c.t, c.fs[self.k].p);
        dial::paint(p, face.as_ref(), &cuts, col, c);
    }

    fn items(&self, _p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, u32)> {
        let t = f.t;
        let mut out = Vec::new();
        let front = px(f.cam, 0.0, 4.0, 1.0).1 - 1.0;
        if self.last(t).is_some_and(|l| !self.words(l, f).is_empty()) {
            out.push((front, WORDS));
        }
        let Some(l) = self.now(t) else {
            return out;
        };
        let (own, foe) = (xz(f.fs[self.k].p), xz(f.fs[1 - self.k].p));
        let ball = px(f.cam, own[0], own[1], 0.6).1;
        if t < self.t_ko {
            out.push((ball - 0.02, HUB));
        }
        // each hand is as deep as where it passes the enemy
        let deep = |a: f64, len: f64| {
            let (c, s) = (dmath::cos(a), dmath::sin(a));
            let along = ((foe[0] - own[0]) * c + (foe[1] - own[1]) * s).clamp(0.8, len);
            px(f.cam, own[0] + along * c, own[1] + along * s, 0.6).1
        };
        let whole = l.one().is_some_and(|one| t >= one);
        if whole {
            let a = l.hand(0, t, own).map_or(0.0, |h| h.bearing);
            out.push((deep(a, LEN[0]), WHOLE));
        } else {
            for (h, which) in [(1, HOUR), (0, MINUTE)] {
                if let Some(q) = l.hand(h, t, own) {
                    out.push((deep(q.bearing, LEN[h]) - 0.001 * h as f64, which));
                }
            }
        }
        if l.touches.iter().any(|q| (0.0..SPARK).contains(&(t - q.t))) || self.bang(l, t).is_some() {
            out.push((front + 0.5, SPARKS));
        }
        out
    }

    fn draw(&self, _p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, which: u32) {
        let t = f.t;
        let mut arr = fr.array();
        let own = xz(f.fs[self.k].p);
        if which == WORDS {
            if let Some(l) = self.last(t) {
                for w in self.words(l, f) {
                    w.draw(&mut arr);
                }
            }
        } else if let Some(l) = self.now(t) {
            let c = px(f.cam, own[0], own[1], HIGH).0;
            match which {
                HUB => hub(&mut arr, f.cam, own, HIGH + f.fs[self.k].lift, l.noon(t)),
                WHOLE => {
                    if let Some(h) = l.hand(0, t, own) {
                        let seat = l.one().map_or(1.0, |one| ss(one, one + SEAT, t));
                        grown(&mut arr, c, l.size(t), |a| {
                            clock::shut(a, f.cam, h.hinge, h.bearing, h.lift, seat);
                        });
                    }
                }
                SPARKS => {
                    for (i, q) in l.touches.iter().enumerate() {
                        let u = (t - q.t) / SPARK;
                        if (0.0..1.0).contains(&u) {
                            let at = px(f.cam, q.at[0], q.at[1], HIGH).0;
                            let col = if q.hand == 0 { PALE_GOLD } else { SILVER };
                            sparks(&mut arr, at, u, 6.0 + i as f64, 5, col, 0.7 * i as f64);
                        }
                    }
                    if let Some((at, u)) = self.bang(l, t) {
                        let at = px(f.cam, at[0], at[1], HIGH).0;
                        sparks(&mut arr, at, u, 17.0, 9, PALE_GOLD, 0.35);
                    }
                }
                _ => {
                    let h = usize::from(which == HOUR);
                    if let Some(q) = l.hand(h, t, own) {
                        grown(&mut arr, c, l.size(t), |a| {
                            if h == 0 {
                                clock::minute(a, f.cam, &q);
                            } else {
                                clock::hour(a, f.cam, &q);
                            }
                        });
                    }
                }
            }
        }
        fr.set_array(&arr, None);
    }
}

impl Closing {
    /// The clap's or the snatched enemy's star at `t`: where, and how much of its life is gone.
    fn bang(&self, l: &Loop, t: f64) -> Option<([f64; 2], f64)> {
        let life = 0.24;
        let clap = l.shut.filter(|s| s.clean).map(|s| (s.t, s.foe));
        let boink = l.boink.map(|b| (b.0, b.1));
        [boink, clap]
            .into_iter()
            .flatten()
            .find(|q| (0.0..life).contains(&(t - q.0)))
            .map(|q| (q.1, (t - q.0) / life))
    }

    /// The words of loop `l` that are on the picture now.
    fn words(&self, l: &Loop, f: &FrameCtx<'_>) -> Vec<Word> {
        let t = f.t;
        let own = xz(f.fs[self.k].p);
        let mut out = Vec::new();
        // a word that came at `t0` stands for `life` seconds, but not after the fight nor in a special
        let mut say = |t0: f64, life: f64, word: &dyn Fn(f64) -> Word| {
            let life = life.min(self.t_end - t0);
            let tau = t - t0;
            if (0.0..life).contains(&tau) {
                let left = (1.0 - ss(0.7 * life, life, tau)).min(self.specials.leave(t0, t));
                if left > 0.0 {
                    out.push(Word { left, ..word(tau) });
                }
            }
        };
        let at = |q: [f64; 2]| px(f.cam, q[0], q[1], HIGH).0;
        for &(tk, m, h) in &l.ticks {
            let Some((a, _)) = l.bearing(h, tk + 0.08) else {
                continue;
            };
            // at the hand's end, on its outer side
            let (r, side) = (LEN[h] + 0.15, 0.55 * l.outward(h));
            let (co, si) = (dmath::cos(a), dmath::sin(a));
            let c = at([own[0] + r * co - side * si, own[1] + r * si + side * co]);
            let (s, ink) = if m == 1 {
                ("TICK", [WHITE, SILVER])
            } else {
                ("TOCK", [CREAM, PALE_GOLD])
            };
            say(tk, 0.36, &|tau| {
                Word::new(s, (c.0, c.1 - 4.0 * ss(0.0, 0.1, tau)), 2, ink)
            });
        }
        if let Some(s) = l.shut.filter(|s| s.clean) {
            // BOINK takes its place
            let life = l.boink.map_or(0.62, |b| b.0 - s.t);
            say(s.t, life, &|tau| {
                // it rings: a pixel or two up and down
                let ring = 3.0 * dmath::exp(-tau / 0.12) * dmath::sin(2.0 * PI * tau / 0.1);
                let c = at(s.word);
                Word::new(
                    "DONG",
                    (c.0, c.1 + ring.round()),
                    if tau < 0.05 { 5 } else { 4 },
                    [CREAM, PALE_GOLD],
                )
            });
        } else if let Some(s) = l.shut {
            say(s.t, 0.4, &|_| Word::new("TK", at(s.word), 2, [WHITE, SILVER]));
        }
        if let Some((tb, q, way)) = l.boink {
            say(tb, 0.62, &|tau| {
                // on the other side of the hands
                let c = at([q[0] - 2.0 * way[0], q[1] - 1.7 * way[1]]);
                let hop = 6.0 * dmath::exp(-tau / 0.14) * dmath::sin(2.0 * PI * tau / 0.16).abs();
                Word::new(
                    "BOINK",
                    (c.0, c.1 - hop),
                    if tau < 0.05 { 4 } else { 3 },
                    [WHITE, CREAM],
                )
            });
        }
        if let Some((tk, q)) = l.kcot {
            say(tk, 0.7, &|tau| {
                let c = at(q);
                let sway = (2.0 * dmath::sin(2.0 * PI * tau / 0.12) * (1.0 - tau / 0.7)).round();
                Word {
                    mirror: true,
                    ..Word::new("TOCK", (c.0 + sway, c.1), 3, [WHITE, RED])
                }
            });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A loop at 0 with noon to the right: the minute hand on the near side, a TICK at .5, a clean clap at 1.5.
    fn a_loop(side: f64) -> Loop {
        let step = |t: f64, from: f64, to: f64, secs: f64, why: i64| Move { t, from, to, secs, why };
        let hand = |s: f64, last: Move| {
            vec![
                step(0.0, s * 2.95, s * 0.96, 0.08, 0),
                step(0.5, s * 0.96, s * 0.6, 0.08, TICKS),
                last,
            ]
        };
        Loop {
            t0: 0.0,
            out: true,
            noon: vec![(0.0, 0.0)],
            side,
            hands: [
                hand(side, step(1.5, side * 0.6, 0.0, 0.07, CLAPS)),
                hand(-side, step(1.5, -side * 0.6, -side * 2.0 * PI, WHIRL, WHIRLS)),
            ],
            ticks: vec![(0.5, 1, 0), (1.0, 2, 1)],
            touches: Vec::new(),
            pin: None,
            shut: Some(Shut {
                t: 1.5,
                clean: true,
                foe: [1.6, 0.0],
                way: [0.0, -side],
                caught: false,
                grip: [side * 0.3, -side * 0.3],
                word: [0.0; 2],
            }),
            taut: None,
            boink: None,
            kcot: None,
            end: 2.0,
            fold: Some(0),
        }
    }

    /// Between its jumps a hand draws back and shivers only away from the enemy, whichever side it is on.
    #[test]
    fn a_hand_never_leans_into_the_enemy() {
        for side in [1.0, -1.0] {
            let l = a_loop(side);
            for h in 0..2 {
                for i in 0..160 {
                    let t = 0.1 + f64::from(i) / 120.0;
                    let (drawn, there) = (l.swung(h, t).unwrap().0, l.bearing(h, t).unwrap().0);
                    if t < 1.5 - SLAM {
                        assert!((drawn - there) * l.outward(h) >= -1e-9, "hand {h} at {t}");
                    }
                }
            }
        }
    }

    /// Both hands bite on the beat, and have met at noon when the instrument is one again.
    #[test]
    fn the_clap_is_on_the_beat() {
        for side in [1.0, -1.0] {
            let l = a_loop(side);
            let s = l.shut.unwrap();
            for h in 0..2 {
                for t in [s.t - 1e-6, s.t, s.t + 0.5 * HOLD] {
                    assert!(wrap(l.swung(h, t).unwrap().0 - s.grip[h]).abs() < 1e-3);
                }
                assert!(wrap(l.swung(h, l.one().unwrap()).unwrap().0).abs() < 1e-6);
            }
            assert!(l.size(1.0) > 0.99 && l.size(l.until()) < 0.13);
        }
    }

    /// A big word is on the picture and over neither ball, wherever they are.
    #[test]
    fn a_word_finds_room() {
        for i in 0..5 {
            for j in 0..12 {
                let own = [f64::from(i) - 2.0, 0.6 * f64::from(i % 3) - 0.6];
                let a = f64::from(j) * PI / 6.0;
                let (cs, sn) = (dmath::cos(a), dmath::sin(a));
                let foe = [own[0] + 1.7 * cs, own[1] + 1.7 * sn];
                let q = place(own, foe, [-sn, cs]);
                assert!(q[0].abs() < 4.2, "{q:?}");
                for ball in [own, foe] {
                    let (dx, dz) = ((q[0] - ball[0]).abs(), (q[1] - ball[1]).abs());
                    assert!(dx > 1.4 || dz > 0.7, "{q:?} over {ball:?}");
                }
            }
        }
    }
}
