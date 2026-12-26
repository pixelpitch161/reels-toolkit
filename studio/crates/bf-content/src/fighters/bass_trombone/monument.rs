//! MIND THE STEP. (`bf_sim::brain::btrombone::monument`) in the picture: an eight-sided plot opens under the enemy, stone
//! drums shoot up and carry it, turned to marble, into the air, a statue of itself on its own monument. The ball shoots
//! the bottom drum out from under it, again and again, and every time the tower drops a floor. The last one goes through all
//! that is left: the enemy is blown up a little way, hangs there over nothing, and drops. The drums that were shot out
//! slide about the ring, come back off the ropes, and crumble.
//!
//! Heights are only here (the engine's fight is flat): [`Run::height`] lifts the enemy.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::CanvasCtx;
use bf_picture::scene::{self, R_BALL};

use super::row::{self, EDGE, LINE};
use super::stone::{self, BEVEL, Block, CARVED, FLAT, INK, Pose, SIDE, Solid, Spot, W2, drum, mix, part, spring, ss};
use super::wreath::rubble;

// ------------------------------------------------------------------ the engine's numbers (keep in step)

const RISE: f64 = 1.0;
const LAST: f64 = 6.0;
const DROP: f64 = 7.0;
const DRUM_R: f64 = 0.95;
const FRICTION: f64 = 1.3;

// ------------------------------------------------------------------ the picture's

/// How tall the whole tower is, whatever its floors.
const TALL: f64 = 2.15;
/// How fast a dropped floor falls.
const G: f64 = 17.0;
/// Seconds a broken drum's pieces fly, and a tower that is let go takes to sink.
const BURST: f64 = 0.7;
const SINK: f64 = 0.4;
/// How far up the last shot blows the enemy, and the shares of the time to its landing that it goes up and hangs.
const BLOWN: f64 = 1.35;
const UP: f64 = 0.24;
const HANG: f64 = 0.68;
/// Across the screen, left to right, on the floor.
const U: W2 = [std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2];

/// One MIND THE STEP.
#[derive(Clone, Debug)]
pub struct Run {
    t0: f64,
    beat: f64,
    drums: usize,
    from: W2,
    at: W2,
    /// The shots: when, which way, how many drums are left.
    shots: Vec<(f64, f64, usize)>,
    /// The last: when, which way, how many drums burst.
    last: Option<(f64, W2, usize)>,
    /// When the enemy came down.
    splat: Option<f64>,
    /// It was let go.
    broke: Option<f64>,
}

/// A drum on the loose: its way in pieces, each from a time, a place and a speed.
#[derive(Clone, Debug)]
pub struct Loose {
    id: i64,
    h: f64,
    legs: Vec<(f64, W2, W2)>,
    gone: Option<f64>,
}

/// Reads one event into the monuments and their loose drums.
pub fn read(runs: &mut Vec<Run>, loose: &mut Vec<Loose>, e: &Event) {
    let t = e.t;
    match e.kind.as_str() {
        "gs_mon" => runs.push(Run {
            t0: e.f(5),
            beat: e.f(6).max(0.05),
            drums: e.i(4).max(1) as usize,
            from: [e.f(7), e.f(8)],
            at: [e.f(9), e.f(10)],
            shots: Vec::new(),
            last: None,
            splat: None,
            broke: None,
        }),
        "gs_shot" => {
            if let Some(r) = runs.last_mut() {
                r.shots.push((t, e.f(4), e.i(7).max(0) as usize));
            }
        }
        "gs_last" => {
            if let Some(r) = runs.last_mut() {
                r.last = Some((t, [e.f(5), e.f(6)], e.i(7).max(0) as usize));
            }
        }
        "gs_splat" => {
            if let Some(r) = runs.last_mut() {
                r.splat = Some(t);
            }
        }
        "gs_mbreak" => {
            if let Some(r) = runs.last_mut() {
                r.broke = Some(t);
            }
        }
        "gs_drum" => {
            let id = e.i(3);
            let leg = (t, [e.f(4), e.f(5)], [e.f(6), e.f(7)]);
            match loose.iter_mut().rev().find(|d| d.id == id && d.gone.is_none()) {
                Some(d) => d.legs.push(leg),
                None => loose.push(Loose {
                    id,
                    h: runs.last().map_or(0.4, Run::floor),
                    legs: vec![leg],
                    gone: None,
                }),
            }
        }
        "gs_crumble" => {
            let id = e.i(3);
            if let Some(d) = loose.iter_mut().rev().find(|d| d.id == id && d.gone.is_none()) {
                d.gone = Some(t);
            }
        }
        _ => {}
    }
}

impl Run {
    /// How tall one of its drums is.
    fn floor(&self) -> f64 {
        TALL / self.drums as f64
    }

    /// When nothing of it is left.
    fn over(&self, t_end: f64) -> f64 {
        self.last
            .map(|l| l.0 + BURST.max((DROP - LAST) * self.beat))
            .or(self.broke.map(|b| b + SINK))
            .unwrap_or(t_end + SINK)
    }

    pub fn shows(&self, t: f64, t_end: f64) -> bool {
        t >= self.t0 && t <= self.over(t_end)
    }

    /// Whether the enemy stands on it at `t`.
    fn holds(&self, t: f64) -> bool {
        t >= self.t0 && self.last.is_none_or(|l| t < l.0) && self.broke.is_none_or(|b| t < b)
    }

    /// How much of the enemy is marble at `t`: it is itself again as the tower goes.
    pub fn statue(&self, t: f64) -> f64 {
        let end = self.last.map(|l| l.0).or(self.broke).unwrap_or(f64::MAX);
        part(self.t0, self.t0 + 0.6 * self.beat, t) * (1.0 - part(end, end + 0.12, t))
    }

    /// How many drums stand at `t`, and how high the lowest one's foot is.
    fn stack(&self, t: f64) -> (usize, f64) {
        let h = self.floor();
        let b = (t - self.t0) / self.beat;
        if self.shots.is_empty() || t < self.shots[0].0 {
            return (self.drums, -(TALL + 0.1) * (1.0 - spring(part(RISE, RISE + 0.42, b))));
        }
        let i = self.shots.partition_point(|s| s.0 <= t) - 1;
        let (ts, _, left) = self.shots[i];
        let s = t - ts;
        let y = h - 0.5 * G * s * s;
        let land = (2.0 * h / G).sqrt();
        let y = if s < land {
            y
        } else {
            // it jumps once more, a little
            let v = (s - land) / 0.13;
            if v < 1.0 { 0.18 * h * 4.0 * v * (1.0 - v) } else { 0.0 }
        };
        (left, y)
    }

    /// How far the drum `i` floors up sways to the side, after each shot.
    fn sway(&self, t: f64, i: f64) -> f64 {
        let Some(&(ts, dir, _)) = self.shots.iter().rev().find(|s| s.0 <= t) else {
            return 0.0;
        };
        let s = t - ts;
        -dir * 0.045 * i * dmath::exp(-4.5 * s) * dmath::sin(17.0 * s)
    }

    /// Where the tower stands.
    fn at(&self, t: f64) -> W2 {
        let u = ss(0.0, RISE * self.beat, t - self.t0);
        [
            self.from[0] + (self.at[0] - self.from[0]) * u,
            self.from[1] + (self.at[1] - self.from[1]) * u,
        ]
    }

    /// How high the enemy is at `t`, and how far it sways across the screen; `None` once it is down.
    pub fn height(&self, t: f64) -> Option<(f64, f64)> {
        let h = self.floor();
        if self.holds(t) {
            let (n, y) = self.stack(t);
            return Some(((n as f64 * h + y).max(0.0), self.sway(t, n as f64)));
        }
        if let (Some((t1, _, n)), None) = (self.last, self.broke) {
            // up with the blast, a moment over nothing, and down onto the floor on its beat
            let end = self.splat.unwrap_or(t1 + (DROP - LAST) * self.beat);
            let u = (t - t1) / (end - t1).max(0.05);
            let (from, top) = (n as f64 * h, n as f64 * h + BLOWN);
            let y = if u < UP {
                let v = 1.0 - u / UP;
                top - (top - from) * v * v
            } else if u < 1.0 {
                let v = part(HANG, 1.0, u);
                top * (1.0 - v * v)
            } else {
                // one bounce
                let v = (t - end) / 0.2;
                1.0 * v * (1.0 - v)
            };
            let shiver = if (UP..HANG).contains(&u) {
                0.03 * dmath::sin(70.0 * t)
            } else {
                0.0
            };
            return (y > 0.0).then_some((y, shiver));
        }
        let t1 = self.broke?;
        let s = t - t1;
        let y = self.stack(t1).0 as f64 * h + 0.5 * s - 0.5 * G * s * s;
        (s >= 0.0 && y > 0.0 && s < 1.0).then_some((y, 0.0))
    }

    /// The plot under it, eight-sided, in the enemy's colour, painted onto the lit canvas.
    pub fn paint(&self, col: &mut [V3], c: &CanvasCtx<'_>, foe: V3, t_end: f64) {
        let t = c.t;
        let end = self
            .last
            .map(|l| l.0 + (DROP - LAST) * self.beat + 0.5)
            .or(self.broke)
            .unwrap_or(t_end);
        if t < self.t0 || t > end + 0.35 {
            return;
        }
        let k = part(self.t0, self.t0 + 0.1, t) * (1.0 - part(end, end + 0.35, t));
        let at = self.at(t);
        let open = ss(0.0, 0.7 * self.beat, t - self.t0);
        let r = (DRUM_R + 0.3) * (0.4 + 0.6 * open);
        let side = |q: W2| {
            // the distance to an eight-sided edge
            let a = dmath::atan2(q[1], q[0]);
            let w = TAU / 8.0;
            let e = (a / w).round() * w;
            q[0] * dmath::cos(e) + q[1] * dmath::sin(e) - r
        };
        for (j, px) in col.iter_mut().enumerate() {
            let q = [c.sxp[j] - at[0], c.szp[j] - at[1]];
            if q[0].abs() > 1.9 || q[1].abs() > 1.9 {
                continue;
            }
            let d = side(q);
            if d > 0.12 {
                continue;
            }
            if d < 0.0 {
                // the far wall of the hole, then its dark
                let deep = side([q[0] - 0.14 * open, q[1] - 0.14 * open]);
                let inside = if deep < 0.0 {
                    mix(INK, foe, 0.08)
                } else {
                    mix(stone::DARK, INK, (0.2 + 3.0 * deep).min(0.8))
                };
                *px = mix(*px, inside, 0.92 * k);
            }
            if d.abs() < LINE {
                *px = mix(*px, foe, k);
            } else if d.abs() < LINE + EDGE {
                *px = mix(*px, INK, 0.7 * k);
            }
        }
        // the floor breaks where it comes down
        if let Some(ts) = self.splat.filter(|&s| t >= s) {
            row::cracks(
                col,
                c,
                at,
                &side,
                0.9 * part(ts, ts + 0.06, t),
                0.8 * k,
                (self.t0 * 977.0) as u64,
            );
        }
    }

    /// The tower's stones at `t` (and what is left of it as it bursts).
    pub fn block<'a>(&self, t: f64, foe: V3, t_end: f64) -> Block<'a> {
        let mut out = Block::new();
        let h = self.floor();
        if let Some((t1, way, n)) = self.last.filter(|l| t >= l.0) {
            let s = t - t1;
            if s < BURST {
                for i in 0..n {
                    let at = scene::to_world(self.at[0], self.at[1], (i as f64 + 0.5) * h);
                    rubble(&mut out, at, stone::way3(way), 9, 0.2, s, 900 + 40 * i as u64);
                }
            }
            return out;
        }
        let (n, y) = self.stack(t.min(self.broke.unwrap_or(f64::MAX)));
        let go = self.broke.unwrap_or(t_end);
        let down = part(go, go + SINK, t);
        let at = self.at(t);
        let first = self.drums - n;
        for i in 0..n {
            let id = first + i;
            let y = y + i as f64 * h - down * down * (TALL + 0.3);
            if y < -h {
                continue;
            }
            let off = self.sway(t, i as f64 + 0.5) + 0.05 * dmath::sin(2.4 * id as f64);
            let o = [at[0] + U[0] * off, at[1] + U[1] * off];
            let top = i + 1 == n;
            let r = if top { DRUM_R + 0.06 } else { DRUM_R };
            out.add(barrel(o, y, r, h, 0.7 * id as f64, id as u64, top.then_some(foe)));
        }
        out
    }

    /// Where the tower is drawn among the balls: behind the enemy on it, by its foot.
    pub fn depth(&self, cam: &Cam, t: f64) -> f64 {
        let at = self.at(t);
        cam.depth(&[scene::to_world(at[0], at[1], 0.35)])[0]
    }

    /// The moments it throws up dust: when, where, how hard.
    pub fn thumps(&self) -> Vec<(f64, W2, f64)> {
        let land = (2.0 * self.floor() / G).sqrt();
        let mut out: Vec<(f64, W2, f64)> = self.shots.iter().map(|s| (s.0 + land, self.at, 0.6)).collect();
        let up = self.t0 + RISE * self.beat;
        if self.broke.is_none_or(|b| b > up) && !self.shots.is_empty() {
            out.push((up, self.at, 1.0));
        }
        out.extend(self.last.map(|l| (l.0, self.at, 1.2)));
        out.extend(self.splat.map(|t| (t, self.at, 1.7)));
        out
    }
}

/// A stone drum at `at`, its foot at height `y`, turned by `a`; with a band in the colour `band` round it.
fn barrel<'a>(at: W2, y: f64, r: f64, h: f64, a: f64, seed: u64, band: Option<V3>) -> Solid<'a> {
    let pose = Pose {
        o: scene::to_world(at[0], at[1], y),
        x: [dmath::cos(a), 0.0, dmath::sin(a)],
        y: [0.0, 1.0, 0.0],
        z: [-dmath::sin(a), 0.0, dmath::cos(a)],
    };
    Solid::new(
        drum(r, h, 8, 0.055),
        pose,
        Box::new(move |s: &Spot| {
            let v = s.bright(seed);
            if s.part == SIDE {
                let u = s.q[1] / h;
                if let Some(c) = band.filter(|_| (0.3..0.72).contains(&u)) {
                    return s.painted(c, v + 0.12);
                }
                return s.stone(if (0.46..0.56).contains(&u) { v - 0.16 } else { v });
            }
            if s.part == FLAT || s.part == CARVED {
                // a ring cut into its top
                let e = r - (s.q[0] * s.q[0] + s.q[2] * s.q[2]).sqrt();
                if (0.2..0.26).contains(&e) {
                    return s.stone(v - 0.3);
                }
            }
            s.stone(if s.part == BEVEL { v + 0.06 } else { v })
        }),
    )
}

impl Loose {
    /// Where it is at `t`, how fast it goes, how far it has slid.
    fn at(&self, t: f64) -> Option<(W2, W2, f64)> {
        if t < self.legs.first()?.0 {
            return None;
        }
        let i = self.legs.partition_point(|l| l.0 <= t) - 1;
        let slid = |s: f64| (1.0 - dmath::exp(-FRICTION * s)) / FRICTION;
        let size = |v: W2| (v[0] * v[0] + v[1] * v[1]).sqrt();
        let mut far = 0.0;
        for j in 0..i {
            far += size(self.legs[j].2) * slid(self.legs[j + 1].0 - self.legs[j].0);
        }
        let (t0, p, v) = self.legs[i];
        let s = t - t0;
        let k = slid(s);
        let e = dmath::exp(-FRICTION * s);
        Some((
            [p[0] + v[0] * k, p[1] + v[1] * k],
            [v[0] * e, v[1] * e],
            far + size(v) * k,
        ))
    }

    fn end(&self, t_end: f64) -> f64 {
        self.gone.unwrap_or(t_end)
    }

    pub fn shows(&self, t: f64, t_end: f64) -> bool {
        self.legs.first().is_some_and(|l| t >= l.0) && t < self.end(t_end) + BURST
    }

    /// Its stone at `t`, or its pieces, and where it is.
    pub fn block<'a>(&self, t: f64, t_end: f64) -> Option<(Block<'a>, W2)> {
        let end = self.end(t_end);
        let (p, _, far) = self.at(t.min(end))?;
        let mut out = Block::new();
        if t >= end {
            rubble(
                &mut out,
                scene::to_world(p[0], p[1], 0.5 * self.h),
                [0.0, 0.3, 0.0],
                9,
                0.17,
                t - end,
                700 + self.id as u64 * 13,
            );
            return Some((out, p));
        }
        out.add(barrel(p, 0.0, DRUM_R, self.h, 1.4 * far, self.id as u64, None));
        Some((out, p))
    }

    /// How fast it goes at `t`: where, and its speed.
    pub fn speed(&self, t: f64) -> Option<(W2, W2)> {
        self.at(t).map(|(p, v, _)| (p, v))
    }

    pub fn depth(&self, cam: &Cam, at: W2) -> f64 {
        cam.depth(&[scene::to_world(at[0], at[1], R_BALL)])[0]
    }

    /// When and where it crumbles.
    pub fn crumbles(&self) -> Option<(f64, W2)> {
        let t = self.gone?;
        Some((t, self.at(t)?.0))
    }
}

/// How far round a drum is, for the dust.
pub const OUT: f64 = DRUM_R + 0.1;

/// The turn of a point round a circle, for the dust: `i` of `n`.
pub fn around(i: usize, n: usize) -> W2 {
    let a = 2.0 * PI * i as f64 / n as f64;
    [dmath::cos(a), dmath::sin(a)]
}
