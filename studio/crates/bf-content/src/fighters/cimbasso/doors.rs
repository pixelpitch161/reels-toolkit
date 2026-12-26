//! WRONG DOOR in the picture: five painted doors that clack up in an upside-down V, one for each of the cimbasso's valves.
//! A door flies open for the enemy and slams on it; another begins to rattle, light round its edges and across the floor, and
//! throws it out. The last one falls on it, and it comes out through that one too.

use std::sync::OnceLock;

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::state::BallState;
use bf_picture::scene::to_world;

use super::art::{CREAM, GOLD};
use super::bits::{self, Bits, ease_out, rnd};
use super::flat::{Art, Board, INK, P2, Paint, WOOD, draw, mix, quad, round, scale};
use super::nums::doors::{DOORS, HALF, LAST, TALL};

/// Seconds a door takes to come up, beats between two of them, how far they lean back, how thick they are.
const RISE: f64 = 0.15;
const EACH: f64 = 0.25;
const LEAN: f64 = -20.0;
const THICK: f64 = 0.16;
/// Beats a door takes to go over.
const OVER: f64 = 0.5;
/// How far a door opens, in degrees.
const WIDE: f64 = 118.0;
/// The five doors' colours.
const PAINT: [V3; 5] = [
    [218.0, 56.0, 50.0],
    [246.0, 176.0, 40.0],
    [52.0, 104.0, 218.0],
    [36.0, 156.0, 92.0],
    [154.0, 72.0, 194.0],
];
/// The light behind them.
const SHINE: V3 = [255.0, 236.0, 150.0];
const PLANKS: usize = 5;

/// One WRONG DOOR of the fight.
#[derive(Clone, Debug, Default)]
struct Act {
    t0: f64,
    /// Which doors, when: batted at, gone in, lit, thrown out of.
    bat: Vec<(f64, usize)>,
    into: Vec<(f64, usize)>,
    lit: Vec<(f64, usize)>,
    out: Vec<(f64, usize)>,
    /// The last door: when it begins to fall, when it lands and where on it the enemy is.
    fall: Option<f64>,
    slam: Option<(f64, P2)>,
    clack: Vec<(f64, usize)>,
    end: Option<(f64, bool)>,
}

/// The specials of the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Doors {
    all: Vec<Act>,
    beat: f64,
}

/// A point of the ring frame from across the screen and toward the camera.
fn at_ud(q: P2) -> P2 {
    [super::S2 * (q[0] + q[1]), super::S2 * (q[1] - q[0])]
}

const D: P2 = [super::S2, super::S2];

impl Doors {
    pub(super) fn new(beat: f64) -> Doors {
        Doors { all: Vec::new(), beat }
    }

    pub(super) fn read(&mut self, e: &Event) {
        let t = e.t;
        if e.kind == "cd_start" {
            self.all.push(Act {
                t0: t,
                ..Act::default()
            });
            return;
        }
        let Some(a) = self.all.last_mut() else {
            return;
        };
        let door = |i: usize| e.i(i).clamp(0, 4) as usize;
        match e.kind.as_str() {
            "cd_bat" => a.bat.push((t, door(6))),
            "cd_in" => a.into.push((t, door(4))),
            "cd_lit" => a.lit.push((t, door(4))),
            "cd_out" => a.out.push((t, door(4))),
            "cd_fall" => a.fall = Some(t),
            "cd_slam" => a.slam = Some((t, [e.f(4), e.f(5)])),
            "cd_clack" => a.clack.push((t, door(3))),
            "cd_break" if a.end.is_none() => a.end = Some((t, true)),
            "cd_end" => a.end = Some((t, false)),
            _ => {}
        }
    }

    fn act(&self, t: f64) -> Option<&Act> {
        let a = self.all.iter().rev().find(|a| a.t0 <= t)?;
        a.end.is_none_or(|(e, _)| t < e + 0.7).then_some(a)
    }

    /// The enemy behind the doors: gone from sight; small as it goes in, growing as it comes out; flat under the last one.
    pub(super) fn state(&self, st: &mut BallState, t: f64) {
        let Some(a) = self.act(t) else {
            return;
        };
        if a.end.is_some_and(|(e, _)| t >= e) {
            return;
        }
        for (i, &(tb, _)) in a.bat.iter().enumerate() {
            let Some(&(ti, _)) = a.into.get(i) else {
                continue;
            };
            let to = a.out.get(i).map(|o| o.0);
            if t >= tb && t < ti {
                // it dives in at the end of its flight
                let x = ((t - tb) / (ti - tb) - 0.7).max(0.0) / 0.3;
                st.scale *= 1.0 - 0.5 * x;
                st.lift += 0.35 * x;
            } else if t >= ti && to.is_none_or(|to| t < to) {
                st.vis = false;
            } else if let Some(to) = to
                && (to..to + 0.09).contains(&t)
            {
                let x = (t - to) / 0.09;
                st.scale *= 0.5 + 0.5 * x;
                st.lift += 0.35 * (1.0 - x);
                st.air_bias = st.air_bias.max(0.6);
            }
        }
        if let Some((ts, _)) = a.slam {
            let age = t - ts;
            if (0.0..0.1).contains(&age) {
                st.sx = Some(1.25);
                st.sy = Some(0.55);
            } else if (0.1..0.55).contains(&age) {
                // out through the door it lies under
                let x = (age - 0.1) / 0.45;
                st.lift += 1.3 * 4.0 * x * (1.0 - x);
                st.air_bias = st.air_bias.max(0.6);
            }
        }
    }

    /// The doors to paint at `t`: how far from the camera, and which.
    pub(super) fn items(&self, f: &FrameCtx<'_>) -> Vec<(f64, usize)> {
        let Some(a) = self.act(f.t) else {
            return Vec::new();
        };
        (0..5)
            .filter(|&i| a.up(i, f.t, self.beat))
            .map(|i| {
                let p = at_ud(DOORS[i]);
                let lies = a.lands(i).is_some_and(|x| f.t >= x);
                let z = f.cam.depth(&[to_world(p[0], p[1], 0.6)])[0];
                // (what lies on the floor is under everything)
                (if lies { 900.0 - i as f64 } else { z }, i)
            })
            .collect()
    }

    pub(super) fn draw(&self, i: usize, f: &FrameCtx<'_>, fr: &mut Frame) {
        if let Some(a) = self.act(f.t) {
            a.draw(i, f.t, self.beat, f, fr);
        }
    }

    /// The light out of the doors, on any floor.
    pub(super) fn paint(&self, col: &mut [V3], c: &CanvasCtx<'_>) {
        let t = c.t;
        let Some(a) = self.act(t) else {
            return;
        };
        for (i, &door) in DOORS.iter().enumerate() {
            let k = a.light(i, t, self.beat);
            if k <= 0.0 {
                continue;
            }
            let p = at_ud(door);
            let open = a.open(i, t, self.beat) / WIDE;
            // shut, a strip under the door; open, a long wedge
            let reach = 0.35 + 2.9 * open.clamp(0.0, 1.0);
            for (j, out) in col.iter_mut().enumerate() {
                let r = [c.sxp[j] - p[0], c.szp[j] - p[1]];
                let (x, y) = (super::S2 * (r[0] - r[1]), super::S2 * (r[0] + r[1]));
                if y < 0.05 || y > reach || x.abs() > HALF * (0.92 + 0.26 * y) {
                    continue;
                }
                let fade = 1.0 - 0.6 * y / reach;
                *out = mix(*out, SHINE, 0.8 * k * fade);
            }
        }
    }

    /// Dust from under them, and chips of the last one.
    pub(super) fn bits(&self, t: f64, out: &mut Bits) {
        let Some(a) = self.act(t) else {
            return;
        };
        for (i, door) in DOORS.iter().enumerate() {
            let Some(tl) = a.lands(i) else {
                continue;
            };
            let age = t - tl;
            if !(0.0..0.5).contains(&age) {
                continue;
            }
            for j in 0..12u64 {
                let r = |n: u64| rnd(i as u64 * 31 + 3, j * 7 + n);
                let (x, y, dx, dy) = match j % 3 {
                    0 => (-HALF, r(0) * TALL, -1.0, 0.0),
                    1 => (HALF, r(0) * TALL, 1.0, 0.0),
                    _ => ((r(0) - 0.5) * 2.0 * HALF, TALL, 0.0, 1.0),
                };
                let go = 0.1 + 0.7 * ease_out(age / 0.5);
                let q = [door[0] + x + dx * go, door[1] + y + dy * go];
                out.puff(
                    at_ud(q),
                    0.1 + 0.2 * age,
                    (0.16 + 0.14 * r(2)) * (1.0 - age / 0.7),
                    age / 0.5,
                );
            }
        }
        if let Some((ts, p)) = a.slam {
            let age = t - ts;
            if (0.0..0.9).contains(&age) {
                for i in 0..12u64 {
                    let r = |n: u64| rnd(77, i * 11 + n);
                    let th = dmath::TAU * r(0);
                    let s = 0.8 + 2.2 * r(1);
                    let col = if i % 2 == 0 { WOOD } else { PAINT[LAST] };
                    let vel = [dmath::cos(th) * s, dmath::sin(th) * s];
                    out.chip(p, 0.2, vel, 3.0 + 2.4 * r(2), age, 0.14 + 0.14 * r(3), col, 400 + i);
                }
            }
        }
    }
}

impl Act {
    /// When door `i` comes up.
    fn comes(&self, i: usize, beat: f64) -> f64 {
        self.t0 + EACH * i as f64 * beat
    }

    /// When door `i` lands on the floor.
    fn lands(&self, i: usize) -> Option<f64> {
        if i == LAST {
            self.slam.map(|s| s.0)
        } else {
            self.clack.iter().find(|c| c.1 == i).map(|c| c.0)
        }
    }

    fn up(&self, i: usize, t: f64, beat: f64) -> bool {
        if t < self.comes(i, beat) {
            return false;
        }
        if let Some(tl) = self.lands(i) {
            return t < tl + 1.3 * beat + bits::planks_last(PLANKS);
        }
        self.end.is_none_or(|(e, _)| t < e + RISE)
    }

    /// How far door `i` is open, in degrees.
    fn open(&self, i: usize, t: f64, beat: f64) -> f64 {
        for (n, &(tb, d)) in self.bat.iter().enumerate() {
            // for the enemy that flies at it: open at once, and shut on it with a slam
            if d == i && t >= tb && self.end.is_none_or(|(e, _)| t < e) {
                let ti = self.into.get(n).map_or(f64::INFINITY, |x| x.0);
                if t < ti {
                    return WIDE * ease_out((t - tb) / 0.09);
                }
                if t < ti + 0.07 {
                    return WIDE * (1.0 - (t - ti) / 0.07);
                }
            }
        }
        for (n, &(tl, d)) in self.lit.iter().enumerate() {
            if d != i || t < tl {
                continue;
            }
            let to = self.out.get(n).map_or(f64::INFINITY, |x| x.0);
            if t < to {
                // it rattles, a crack open
                if self.end.is_some_and(|(e, _)| t >= e) {
                    return 0.0;
                }
                return 4.0 + 4.0 * dmath::sin(t * 80.0);
            }
            let age = t - to;
            let shut = 0.75 * beat;
            if age < shut {
                let ring = 14.0 * dmath::exp(-age * 9.0) * dmath::sin(age * 38.0);
                return WIDE * ease_out(age / 0.05) + ring;
            }
            if age < shut + 0.08 {
                return WIDE * (1.0 - (age - shut) / 0.08);
            }
        }
        0.0
    }

    /// How bright it is behind door `i`.
    fn light(&self, i: usize, t: f64, beat: f64) -> f64 {
        self.lit
            .iter()
            .enumerate()
            .filter(|(_, l)| l.1 == i && t >= l.0)
            .map(|(n, l)| {
                let off = self.out.get(n).map_or(f64::INFINITY, |x| x.0 + 0.75 * beat + 0.06);
                if t >= off || self.end.is_some_and(|(e, _)| t >= e) {
                    0.0
                } else {
                    ((t - l.0) / 0.06).clamp(0.0, 1.0)
                }
            })
            .fold(0.0, f64::max)
    }

    /// When something last hit door `i`: it shudders.
    fn jolt(&self, i: usize, t: f64) -> f64 {
        let last = self
            .into
            .iter()
            .chain(&self.out)
            .filter(|x| x.1 == i && x.0 <= t)
            .map(|x| t - x.0)
            .fold(f64::INFINITY, f64::min);
        if last < 0.5 {
            7.0 * dmath::exp(-last * 8.0) * dmath::sin(last * 42.0)
        } else {
            0.0
        }
    }

    fn draw(&self, i: usize, t: f64, beat: f64, f: &FrameCtx<'_>, fr: &mut Frame) {
        let set = &set()[i];
        let base = at_ud(DOORS[i]);
        let lands = self.lands(i);
        let x = (t - self.comes(i, beat)) / RISE;
        let mut y = -(TALL + 0.3) * (1.0 - ease_out(x));
        if x > 1.0 && x < 2.6 {
            // it settles with a hop
            y = 0.07 * dmath::sin((x - 1.0) * dmath::PI / 1.6);
        }
        if let Some((e, _)) = self.end
            && lands.is_none()
            && t >= e
        {
            y = -(TALL + 0.3) * ((t - e) / RISE);
        }
        let mut tilt = LEAN + self.jolt(i, t);
        let from = if i == LAST {
            self.fall.unwrap_or(f64::INFINITY)
        } else {
            lands.map_or(f64::INFINITY, |tl| tl - OVER * beat)
        };
        if t >= from {
            let to = lands.unwrap_or(from + 0.6 * beat);
            let x = ((t - from) / (to - from)).clamp(0.0, 1.0);
            tilt = LEAN + (90.0 - LEAN) * dmath::pow(x, 2.4);
        }
        let popped = i == LAST && self.slam.is_some_and(|(ts, _)| t >= ts + 0.09);
        let light = self.light(i, t, beat);
        let b = Board::falling(base, y, D, tilt, THICK);
        let leaves = lands.map(|tl| t - tl - 1.3 * beat);
        let half = HALF + 0.2;
        let gone = |a: f64, v: f64| {
            leaves.is_some_and(|s| bits::plank_gone(a, half, PLANKS, s))
                || (popped && a.abs() < HALF && v < TALL - 0.02)
        };
        let face = if light > 0.0 { &set.lit } else { &set.dark };
        let (top, under) = if tilt < 0.0 {
            (face, &set.back)
        } else {
            (&set.back, face)
        };
        let mut p = Paint::new(top, under);
        p.floor = y < 0.0;
        p.gone = Some(&gone);
        p.hidden = lands.is_none_or(|tl| t < tl);
        if let Some(tl) = lands
            && t >= tl
        {
            p.shade = 0.92 + 0.35 * (1.0 - (t - tl) / 0.1).clamp(0.0, 1.0);
        }
        draw(fr, f, &b, &p);
        // its leaf: on the side that faces the camera, or up out of the door that lies there
        let side = if i >= 3 { -1.0 } else { 1.0 };
        let none = |_: f64, _: f64| false;
        if tilt < 0.0 {
            let deg = self.open(i, t, beat);
            let leaf = Board::leaf(&b, -side * HALF, 0.0, side, deg, 0.09);
            let mut p = Paint::new(&set.leaf, &set.inside);
            p.floor = y < 0.0;
            p.gone = Some(&none);
            // it is bright on the side the light falls on
            p.shade = 1.0 - 0.12 * (deg / WIDE).clamp(0.0, 1.0);
            draw(fr, f, &leaf, &p);
        } else if popped && let Some((ts, _)) = self.slam {
            let age = t - ts - 0.09;
            let deg = if leaves.is_some_and(|s| s > 0.0) {
                0.0
            } else {
                128.0 * ease_out(age / 0.1) + 16.0 * dmath::exp(-age * 7.0) * dmath::sin(age * 30.0)
            };
            if deg > 0.0 {
                let leaf = Board::leaf(&b, -side * HALF, 0.0, side, deg, 0.09);
                draw(fr, f, &leaf, &Paint::new(&set.inside, &set.leaf));
            }
        }
    }
}

/// A door's paint: its frame with the dark behind it, with the light behind it, its back; its leaf, and the leaf's inside.
struct Set {
    dark: Art,
    lit: Art,
    back: Art,
    leaf: Art,
    inside: Art,
}

/// The five doors, painted once.
fn set() -> &'static [Set; 5] {
    static SET: OnceLock<[Set; 5]> = OnceLock::new();
    SET.get_or_init(|| std::array::from_fn(paint))
}

fn paint(i: usize) -> Set {
    let col = PAINT[i];
    let (w, h) = (HALF, TALL);
    let frame = |inside: Option<V3>| {
        let mut f = Art::new(-w - 0.24, 0.0, w + 0.24, h + 0.42);
        f.rect(-w - 0.19, 0.0, w + 0.19, h + 0.19, INK);
        f.rect(-w - 0.14, 0.0, w + 0.14, h + 0.14, CREAM);
        f.rect(-w - 0.14, 0.0, -w - 0.09, h + 0.14, scale(CREAM, 0.8));
        // the cornice, with the valve's number on a brass plate
        f.rect(-w - 0.24, h + 0.12, w + 0.24, h + 0.28, INK);
        f.rect(-w - 0.19, h + 0.15, w + 0.19, h + 0.25, scale(col, 0.8));
        f.disc([0.0, h + 0.2], 0.22, INK);
        f.disc([0.0, h + 0.2], 0.17, GOLD);
        f.words(&(i + 1).to_string(), [0.01, h + 0.2], 0.2, INK);
        f.rect(-w, 0.0, w, h, INK);
        if let Some(c) = inside {
            f.lit(&quad(-w + 0.05, 0.0, w - 0.05, h - 0.05), c);
            f.lit(&quad(-w + 0.2, 0.0, w - 0.2, h - 0.25), mix(c, [255.0; 3], 0.6));
        } else {
            f.rect(-w + 0.05, 0.0, w - 0.05, h - 0.05, [30.0, 18.0, 40.0]);
            f.poly(
                &[[-w + 0.05, 0.0], [w - 0.05, 0.0], [w - 0.3, 0.5], [-w + 0.3, 0.5]],
                [58.0, 40.0, 70.0],
            );
        }
        f
    };
    // the back: the door's other side, the same either way up, because it lands with its top toward the camera
    let panels = |l: &mut Art, a0: f64, c: V3| {
        let (deep, high) = (scale(c, 0.66), mix(c, [255.0; 3], 0.35));
        for (v0, v1) in [(0.22, 1.12), (h - 1.12, h - 0.22)] {
            for (x0, x1) in [(0.22, 0.75), (0.89, 1.42)] {
                l.rect(a0 + x0, v0, a0 + x1, v1, deep);
                l.rect(a0 + x0 + 0.05, v0 + 0.05, a0 + x1, v1, high);
                l.rect(a0 + x0 + 0.05, v0 + 0.05, a0 + x1 - 0.05, v1 - 0.05, c);
            }
        }
    };
    let inner = mix(scale(col, 0.88), CREAM, 0.08);
    let mut back = Art::new(-w - 0.24, 0.0, w + 0.24, h + 0.42);
    back.rect(-w - 0.19, 0.0, w + 0.19, h + 0.25, INK);
    back.rect(-w - 0.14, 0.05, w + 0.14, h + 0.2, CREAM);
    back.rect(-w - 0.14, 0.05, -w - 0.09, h + 0.2, scale(CREAM, 0.8));
    back.rect(-w, 0.06, w, h, INK);
    back.rect(-w + 0.04, 0.1, w - 0.04, h - 0.04, inner);
    panels(&mut back, -w, inner);
    back.disc([w - 0.18, h / 2.0], 0.13, INK);
    back.disc([w - 0.18, h / 2.0], 0.09, GOLD);
    let leaf = |outside: bool| {
        let c = if outside { col } else { scale(col, 0.74) };
        let ww = 2.0 * w;
        let mut l = Art::new(0.0, 0.0, ww, h);
        l.rect(0.0, 0.0, ww, h, INK);
        l.rect(0.04, 0.04, ww - 0.04, h - 0.04, c);
        l.rect(0.04, 0.04, 0.12, h - 0.04, mix(c, [255.0; 3], 0.3));
        let (deep, high) = (scale(c, 0.66), mix(c, [255.0; 3], 0.35));
        let panel = |l: &mut Art, a0: f64, v0: f64, a1: f64, v1: f64| {
            l.rect(a0, v0, a1, v1, deep);
            l.rect(a0 + 0.05, v0, a1, v1 - 0.05, high);
            l.rect(a0 + 0.05, v0 + 0.05, a1 - 0.05, v1 - 0.05, c);
        };
        match i {
            _ if !outside => panels(&mut l, 0.0, c),
            0 => {
                // four panels and a letter box
                for (a0, a1) in [(0.22, 0.74), (0.9, 1.42)] {
                    panel(&mut l, a0, 0.25, a1, 1.0);
                    panel(&mut l, a0, 1.45, a1, 2.3);
                }
                l.rect(0.5, 1.13, 1.14, 1.31, INK);
                l.rect(0.54, 1.17, 1.1, 1.27, GOLD);
            }
            1 => {
                // a round window
                panel(&mut l, 0.24, 0.25, 1.4, 1.05);
                l.disc([w, 1.72], 0.48, INK);
                l.disc([w, 1.72], 0.42, CREAM);
                l.disc([w, 1.72], 0.33, [120.0, 176.0, 210.0]);
                l.poly(
                    &[[0.66, 1.6], [0.86, 1.95], [0.96, 1.92], [0.76, 1.54]],
                    [230.0, 246.0, 255.0],
                );
            }
            2 => {
                // the star's dressing room
                panel(&mut l, 0.24, 0.25, 1.4, 0.95);
                let star = |r: f64| -> Vec<P2> {
                    (0..10)
                        .map(|n| {
                            let th = dmath::PI / 2.0 + dmath::PI * f64::from(n) / 5.0;
                            let q = if n % 2 == 0 { r } else { r * 0.44 };
                            [w + q * dmath::cos(th), 1.66 + q * dmath::sin(th)]
                        })
                        .collect()
                };
                l.poly(&star(0.66), INK);
                l.poly(&star(0.54), GOLD);
            }
            3 => {
                // slats
                let mut v = 0.3;
                while v < h - 0.3 {
                    l.rect(0.24, v, 1.4, v + 0.13, deep);
                    l.rect(0.24, v + 0.09, 1.4, v + 0.13, high);
                    v += 0.24;
                }
            }
            _ => {
                // an arched window with bars
                panel(&mut l, 0.24, 0.25, 1.4, 1.0);
                l.poly(&round([w, 1.7], 0.52, 0.62, 20), INK);
                l.poly(&round([w, 1.7], 0.45, 0.55, 20), [255.0, 214.0, 140.0]);
                l.bar([w, 1.1], [w, 2.3], 0.07, INK);
                l.bar([w - 0.5, 1.7], [w + 0.5, 1.7], 0.07, INK);
            }
        }
        // the knob, away from the hinges
        l.disc([ww - 0.2, 1.2], 0.13, INK);
        l.disc([ww - 0.2, 1.2], 0.09, GOLD);
        l
    };
    Set {
        dark: frame(None),
        lit: frame(Some(SHINE)),
        back,
        leaf: leaf(true),
        inside: leaf(false),
    }
}
