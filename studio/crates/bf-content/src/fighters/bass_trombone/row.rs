//! TOMBSTONES (`bf_sim::brain::btrombone`) in the picture: the enemy's own grave, outlined in its colour, slides over the
//! floor after it; it locks and sinks, a row of gravestones shoots out of the ground from the ball to it, small to big,
//! and falls like dominoes until the big one shuts the grave, the enemy's own instrument carved on its face.
//!
//! The dominoes are worked out from the last to the first ([`Row::lean`]): the big stone falls to the beat, and every
//! stone behind it lies against the back of the next. Where the loose grave is between `gs_plot` and `gs_lock` is not in
//! the events: it is chased here by the engine's rule and drawn onto the place where it locks.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;

use super::portrait::{self, Portrait};
use super::stone::{self, INK, Pose, Solid, Spot, W2, grave, mix, part, plate, spring, ss, v3, way3};

// ------------------------------------------------------------------ the engine's numbers (keep in step)

/// How much longer the grave is than the big stone at each end, and how far from the pebble the ball taps it.
const GAP: f64 = 0.1;
const REACH: f64 = 0.86;
/// The share of the time from the tap to the fall that the smaller stones have.
const CHAIN: f64 = 0.62;

/// How tall stone `i` of a row of `n` is, and how far behind the big one it stands.
fn tall(i: usize, n: usize, h: f64) -> f64 {
    let u = i as f64 / (n - 1).max(1) as f64;
    if n < 2 { h } else { 0.7 + (h - 0.7) * u }
}

fn back(i: usize, n: usize, len: f64) -> f64 {
    let g = |j: usize| 1.0 + 0.35 * j as f64;
    let all: f64 = (0..n.saturating_sub(1)).map(g).sum();
    let rest: f64 = (i..n.saturating_sub(1)).map(g).sum();
    if all > 0.0 { len * rest / all } else { 0.0 }
}

// ------------------------------------------------------------------ the picture's

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// How deep the grave is, and how far a fallen slab stands out of it.
const DEEP: f64 = 0.24;
const PROUD: f64 = 0.1;
/// Seconds a stone takes to shoot up, and from the first of a row to its last (which the falling must not catch up with).
const SHOOT: f64 = 0.13;
const SPROUT: f64 = 0.24;
/// How much of its time the big stone makes up its mind, and how far it tips meanwhile (radians).
const THINK: f64 = 0.42;
const NUDGE: f64 = 0.13;
/// How round a gravestone's head is, as a share of half its width.
pub const DOME: f64 = 0.74;
/// Beats after the fall that the small stones, and the slab, start to sink; seconds they take.
const SMALL_GO: f64 = 0.55;
const SLAB_GO: f64 = 1.9;
const SHUT_GO: f64 = 0.45;
const SINK: f64 = 0.38;
/// Half how wide the grave's edge is drawn (two pixels), and the ink on each side of it (one).
pub const LINE: f64 = 0.03;
pub const EDGE: f64 = 0.028;
/// How far a point under the floor looks moved up the screen, for each unit of its depth.
const SLOPE: f64 = 0.84;

/// The row as it stood when it locked.
#[derive(Clone, Copy, Debug)]
struct Set {
    t: f64,
    plot: W2,
    way: W2,
    n: usize,
    w: f64,
    h: f64,
    len: f64,
    t_tap: f64,
    t_hit: f64,
    /// Where the ball stood.
    me: W2,
    /// How far the row bends from its big stone back to the pebble.
    turn: f64,
}

/// How it fell.
#[derive(Clone, Copy, Debug)]
struct Fall {
    t: f64,
    way: W2,
    how: i64,
}

/// A row, from the loose grave to the shut one.
#[derive(Clone, Debug)]
pub struct Row {
    t0: f64,
    t_lock: f64,
    from: W2,
    w: f64,
    h: f64,
    /// How fast the loose grave slides.
    v: f64,
    beat: f64,
    set: Option<Set>,
    tap: Option<f64>,
    fall: Option<Fall>,
    off: Option<f64>,
    /// The loose grave's middle, sixty times a second from `t0`, and the way it lies.
    slid: Vec<W2>,
    lies: W2,
}

/// One stone of a row at a moment.
#[derive(Clone, Copy, Debug)]
pub struct Stone {
    pub pose: Pose,
    pub w: f64,
    pub h: f64,
    pub th: f64,
    pub seed: u64,
    /// Whether it is the big one, with the carving, and how it lies: 0 upright, 1 flat.
    pub big: bool,
    pub flat: f64,
    /// Whether there are words over its carving.
    pub words: bool,
}

/// Reads one event of the fighter's into the rows.
pub fn read(rows: &mut Vec<Row>, e: &Event, beat: f64) {
    let t = e.t;
    if e.kind == "gs_plot" {
        rows.push(Row {
            t0: t,
            t_lock: e.f(3),
            from: [e.f(6), e.f(7)],
            w: e.f(8),
            h: e.f(9),
            v: e.f(11),
            beat,
            set: None,
            tap: None,
            fall: None,
            off: None,
            slid: Vec::new(),
            lies: [S2, S2],
        });
        return;
    }
    let Some(r) = rows.last_mut().filter(|r| r.off.is_none() && r.fall.is_none()) else {
        return;
    };
    match e.kind.as_str() {
        "gs_lock" => {
            r.t_lock = t;
            r.set = Some(Set {
                t,
                plot: [e.f(3), e.f(4)],
                way: [e.f(5), e.f(6)],
                n: e.i(7).max(1) as usize,
                w: e.f(8),
                h: e.f(9),
                len: e.f(10),
                t_tap: e.f(11),
                t_hit: e.f(12),
                me: [e.f(13), e.f(14)],
                turn: e.f(15),
            });
        }
        "gs_wait" => r.t_lock = e.f(3),
        "gs_tap" => r.tap = Some(t),
        "gs_fall" => {
            r.fall = Some(Fall {
                t,
                way: [e.f(5), e.f(6)],
                how: e.i(9),
            });
        }
        "gs_off" => r.off = Some(t),
        _ => {}
    }
}

fn sub(a: W2, b: W2) -> W2 {
    [a[0] - b[0], a[1] - b[1]]
}

fn add(a: W2, b: W2, k: f64) -> W2 {
    [a[0] + b[0] * k, a[1] + b[1] * k]
}

fn len(a: W2) -> f64 {
    (a[0] * a[0] + a[1] * a[1]).sqrt()
}

/// The way from `a` to `b`, turned `u` of the angle between them.
fn swing(a: W2, b: W2, u: f64) -> W2 {
    let (x, y) = (dmath::atan2(a[1], a[0]), dmath::atan2(b[1], b[0]));
    let mut d = y - x;
    while d > PI {
        d -= 2.0 * PI;
    }
    while d < -PI {
        d += 2.0 * PI;
    }
    [dmath::cos(x + d * u), dmath::sin(x + d * u)]
}

impl Row {
    /// Works out where the loose grave slid, from where the balls were.
    pub fn slide(&mut self, p: &PictureCtx, k: usize) {
        const DT: f64 = 1.0 / 60.0;
        let end = self
            .set
            .map(|s| s.t)
            .or(self.off)
            .unwrap_or(self.t_lock)
            .min(p.t_ko)
            .max(self.t0);
        let n = ((end - self.t0) / DT).ceil() as usize + 1;
        let mut at = self.from;
        // it lies the way it will lock from the start: a mark that spins is no grave
        let way = self.set.map_or([S2, S2], |s| s.way);
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let t = self.t0 + i as f64 * DT;
            let foe = p.run.p(p.sim_i(t), 1 - k);
            let was = p.run.p(p.sim_i(t - 0.1), 1 - k);
            // ahead of the enemy, as the engine's leads it
            let to = add(foe, sub(foe, was), 0.35 / 0.1);
            let lim = 2.6;
            let q = sub([to[0].clamp(-lim, lim), to[1].clamp(-lim, lim)], at);
            let d = len(q);
            if d > 1e-9 {
                at = add(at, q, (self.v * DT / d).min(1.0));
            }
            out.push(at);
        }
        // onto the place where it locks
        if let (Some(s), Some(&last)) = (self.set, out.last()) {
            let miss = sub(s.plot, last);
            let m = (out.len() - 1).max(1) as f64;
            for (i, q) in out.iter_mut().enumerate() {
                let u = i as f64 / m;
                *q = add(*q, miss, u * u);
            }
        }
        (self.slid, self.lies) = (out, way);
    }

    /// When it is gone from the picture for good.
    pub fn over_at(&self) -> f64 {
        match (self.fall, self.off, self.set) {
            (Some(f), _, _) => f.t + SLAB_GO * self.beat + SINK + 0.4,
            (_, Some(t), _) => t + SINK + 0.4,
            (_, _, Some(s)) => s.t_hit + SLAB_GO * self.beat + SINK + 0.4,
            _ => self.t_lock + 0.5,
        }
    }

    /// Whether anything of it may show at `t`.
    pub fn shows(&self, t: f64) -> bool {
        t >= self.t0 && t <= self.over_at() + 0.6
    }

    /// Whether it locked at `t`.
    pub fn locked(&self, t: f64) -> bool {
        self.set.is_some_and(|s| (s.t - t).abs() < 1e-6)
    }

    /// Whether the ball is marble for it at `t`: 0 to 1.
    pub fn marble(&self, t: f64) -> f64 {
        let Some(s) = self.set else { return 0.0 };
        let end = self.fall.map_or(self.off.unwrap_or(s.t_hit), |f| f.t);
        part(s.t, s.t + 0.07, t) * (1.0 - part(end + 0.12, end + 0.22, t))
    }

    /// The tap: when, and the way it goes.
    pub fn tapped(&self) -> Option<(f64, W2)> {
        Some((self.tap?, self.place(&self.set?, 0).1))
    }

    /// How high the ball is on its way to the pebble, as the stones shoot up: the farther it has to go, the higher.
    pub fn hop(&self, t: f64) -> f64 {
        let Some(s) = self.set else { return 0.0 };
        let (pebble, dir) = self.place(&s, 0);
        let far = len(sub(add(pebble, dir, -REACH), s.me));
        let u = part(s.t, s.t_tap - 0.04, t);
        if self.off.is_some_and(|o| t >= o) {
            0.0
        } else {
            (0.6 * far).min(0.7) * dmath::sin(PI * u)
        }
    }

    /// The row's stones as it locked: when, each one's foot and size.
    pub fn sprouts(&self) -> Vec<(f64, W2, f64)> {
        let Some(s) = self.set else { return Vec::new() };
        (0..s.n)
            .map(|i| (self.up_at(&s, i), self.place(&s, i).0, self.wide(&s, i)))
            .collect()
    }

    fn foot(&self, s: &Set) -> W2 {
        add(s.plot, s.way, -(0.5 * s.h + GAP))
    }

    /// Where stone `i` stands and the way it falls: the row bends evenly.
    fn place(&self, s: &Set, i: usize) -> (W2, W2) {
        let foot = self.foot(s);
        let b = back(i, s.n, s.len);
        if s.turn.abs() < 1e-6 {
            return (add(foot, s.way, -b), s.way);
        }
        let (r, a) = (s.len / s.turn, s.turn * b / s.len);
        let side = [-s.way[1], s.way[0]];
        let (sin, cos) = (dmath::sin(a), dmath::cos(a));
        (
            add(add(foot, s.way, -r * sin), side, -r * (1.0 - cos)),
            [s.way[0] * cos + side[0] * sin, s.way[1] * cos + side[1] * sin],
        )
    }

    fn wide(&self, s: &Set, i: usize) -> f64 {
        if i + 1 == s.n {
            s.w
        } else {
            0.52 + (0.8 * s.w - 0.52) * i as f64 / (s.n - 1) as f64
        }
    }

    fn up_at(&self, s: &Set, i: usize) -> f64 {
        s.t + SPROUT * i as f64 / (s.n - 1).max(1) as f64
    }

    /// When stone `i` meets the next one, as a share of the time from the tap to the fall (the notes of
    /// `sound::walk` sound then).
    fn meets(i: usize, n: usize) -> f64 {
        CHAIN * dmath::pow((i + 1) as f64 / n.saturating_sub(1).max(1) as f64, 0.9)
    }

    /// How far each stone has tipped over at `t`, in radians: the last is nudged, thinks about it, and falls to the beat;
    /// each before it lies against the next one's back.
    fn lean(&self, s: &Set, t: f64) -> Vec<f64> {
        let n = s.n;
        let Some(t_tap) = self.tap else { return vec![0.0; n] };
        let t_hit = self.fall.map_or(s.t_hit, |f| f.t);
        let share = part(t_tap, t_hit, t);
        let from = |i: usize| if i == 0 { 0.0 } else { Row::meets(i - 1, n) };
        let mut out = vec![0.0; n];
        let u = part(from(n - 1), 1.0, share);
        let fall = dmath::pow(part(THINK, 1.0, u), 1.9);
        let mut a = NUDGE * dmath::sin(0.8 * PI * part(0.0, THINK, u)) * (1.0 - fall) + 0.5 * PI * fall;
        if share >= 1.0 {
            // it jumps once, a little
            let since = t - t_hit;
            a -= 0.05 * (1.0 - part(0.0, 0.16, since)) * dmath::sin(PI * part(0.0, 0.16, since));
        }
        out[n - 1] = a;
        for i in (0..n.saturating_sub(1)).rev() {
            let h = tall(i, n, s.h);
            let g = (back(i, n, s.len) - back(i + 1, n, s.len) - thick(false, s.h)).max(0.05);
            let meet = Row::meets(i, n);
            out[i] = if share < meet {
                let u = part(from(i), meet, share);
                dmath::asin((g / h).min(1.0)) * dmath::pow(u, 1.7)
            } else {
                let next = out[i + 1];
                (next + dmath::asin((g * dmath::cos(next) / h).clamp(0.0, 1.0))).min(1.42)
            };
        }
        out
    }

    /// Its stones at `t`, small to big; none while it is loose or gone. `t_end` is when everything sinks (the end of the
    /// fight).
    pub fn stones(&self, t: f64, t_end: f64) -> Vec<Stone> {
        let Some(s) = self.set else { return Vec::new() };
        if t < s.t || t > self.over_at() + 1.0 {
            return Vec::new();
        }
        let lean = self.lean(&s, t);
        let mut out = Vec::new();
        for (i, &lean) in lean.iter().enumerate().take(s.n) {
            let big = i + 1 == s.n;
            let (h, w) = (tall(i, s.n, s.h), self.wide(&s, i));
            let up = spring(part(self.up_at(&s, i), self.up_at(&s, i) + SHOOT, t));
            if up <= 0.0 {
                continue;
            }
            let (at, way) = self.place(&s, i);
            let way = match self.fall {
                Some(f) if big => swing(s.way, f.way, ss(0.05, 0.9, lean / (0.5 * PI))),
                _ => way,
            };
            let flat = part(0.0, 0.5 * PI, lean);
            let th = thick(big, s.h);
            // shut into the grave as it lands; a miss lies flush
            let missed = self.fall.is_some_and(|f| f.how == 0);
            let proud = if missed { 0.03 } else { PROUD };
            let into = if big { (th - proud) * ss(0.86, 1.0, flat) } else { 0.0 };
            let go = match (self.fall, self.off) {
                (Some(f), _) if big && missed => f.t + SHUT_GO * self.beat,
                (Some(f), _) if big => f.t + SLAB_GO * self.beat,
                (Some(f), _) => f.t + SMALL_GO * self.beat,
                (_, Some(o)) => o,
                _ => f64::MAX,
            };
            let gone = part(go.min(t_end), go.min(t_end) + SINK, t);
            let y = -(1.0 - up) * (h + 0.1) - into - gone * gone * (h.min(1.5) * dmath::cos(lean).max(0.28) + 0.2);
            out.push(Stone {
                pose: Pose::upright(at, y, way).tipped(lean),
                w,
                h,
                th,
                seed: (self.t0 * 1000.0) as u64 + i as u64 * 7,
                big,
                flat,
                words: false,
            });
        }
        out
    }

    /// Whether the slab that shuts the grave carries the enemy's portrait: not when it fell on nobody.
    pub fn carved(&self) -> bool {
        self.fall.is_none_or(|f| f.how != 0)
    }

    /// The grave on the floor: painted onto the lit canvas in the enemy's colour `foe`.
    pub fn paint(&self, col: &mut [V3], c: &CanvasCtx<'_>, foe: V3, t_end: f64) {
        let t = c.t;
        if t < self.t0 || t > self.over_at() + 0.5 {
            return;
        }
        let (at, way, w, h, sunk) = match self.set {
            Some(s) if t >= s.t => (s.plot, s.way, s.w, s.h, part(s.t, s.t + 0.09, t)),
            _ => {
                let i = ((t - self.t0) * 60.0).max(0.0) as usize;
                let Some(&q) = self.slid.get(i.min(self.slid.len().saturating_sub(1))) else {
                    return;
                };
                (q, self.lies, self.w, self.h, 0.0)
            }
        };
        let (go, over) = match (self.fall, self.off) {
            (Some(f), _) if f.how == 0 => (f.t + SHUT_GO * self.beat, SINK),
            (Some(f), _) => (f.t + SLAB_GO * self.beat, SINK),
            (_, Some(o)) => (o, 0.25),
            _ if self.set.is_none() => (self.t_lock, 0.2),
            _ => (f64::MAX, SINK),
        };
        let go = go.min(t_end);
        let k = part(self.t0, self.t0 + 0.12, t) * (1.0 - part(go, go + over, t));
        if k <= 0.0 {
            return;
        }
        // at the lock it snaps: a size too big, then right
        let snap = if sunk > 0.0 { 0.0 } else { 0.05 };
        let flash = self
            .set
            .map_or(0.0, |s| if t < s.t { 0.0 } else { 1.0 - part(s.t, s.t + 0.2, t) });
        let grave = Grave {
            at,
            way,
            w,
            h,
            sunk,
            snap,
            flash,
            k,
        };
        let sdf = grave.paint(col, c, foe);
        // the floor cracks round a grave that has shut on somebody
        if let Some(f) = self.fall.filter(|f| f.how != 0 && t >= f.t) {
            let a = (1.0 - part(f.t + 1.2 * self.beat, f.t + 2.2 * self.beat, t)) * 0.75;
            let far = 0.6 * part(f.t, f.t + 0.06, t);
            cracks(col, c, at, &sdf, far, a, (self.t0 * 977.0) as u64);
        }
    }
}

/// A grave on the floor: its middle, the way its stone falls, its size, how much of it is a hole and not a mark, how
/// much too big it is, how bright it flashes, and how much of it shows.
#[derive(Clone, Copy, Debug)]
pub struct Grave {
    pub at: W2,
    pub way: W2,
    pub w: f64,
    pub h: f64,
    pub sunk: f64,
    pub snap: f64,
    pub flash: f64,
    pub k: f64,
}

impl Grave {
    /// Painted onto the lit canvas, its edge in `foe`; how far a point is from that edge (from its middle, below zero
    /// inside).
    pub fn paint(self, col: &mut [V3], c: &CanvasCtx<'_>, foe: V3) -> impl Fn(W2) -> f64 + use<> {
        let Grave {
            at,
            way,
            w,
            h,
            sunk,
            snap,
            flash,
            k,
        } = self;
        let (hl, hw) = (0.5 * h + GAP + snap, 0.5 * w + 0.07 + snap);
        let side = [-way[1], way[0]];
        let reach = (hl * hl + hw * hw).sqrt() + 0.4;
        // where a point at the grave's bottom shows: moved up the screen
        let up = [-SLOPE * DEEP / std::f64::consts::SQRT_2; 2];
        let sdf = move |q: W2| {
            let (a, b) = (
                (q[0] * way[0] + q[1] * way[1]).abs() - (hl - 0.16),
                (q[0] * side[0] + q[1] * side[1]).abs() - (hw - 0.16),
            );
            (a.max(0.0) * a.max(0.0) + b.max(0.0) * b.max(0.0)).sqrt() + a.max(b).min(0.0) - 0.16
        };
        let run = c.t * 1.6;
        for (j, px) in col.iter_mut().enumerate() {
            let q = [c.sxp[j] - at[0], c.szp[j] - at[1]];
            if q[0].abs() > reach || q[1].abs() > reach {
                continue;
            }
            let d = sdf(q);
            if d > 0.3 {
                continue;
            }
            let v = px;
            if d < 0.0 {
                if sunk > 0.0 {
                    // the hole: its far wall, then its floor
                    let deep = sdf(add(q, up, sunk));
                    let inside = if deep < 0.0 {
                        mix(INK, foe, 0.05 + 0.1 * (1.0 + deep * 3.0).max(0.0))
                    } else {
                        mix(stone::DARK, INK, (0.25 + deep * 4.0 / DEEP * 0.2).min(0.8))
                    };
                    *v = mix(*v, inside, 0.93 * k);
                } else {
                    *v = mix(mix(*v, INK, 0.42 * k), foe, 0.1 * k);
                }
            }
            // its edge, in the enemy's colour, a light running round it while it hunts
            let ang = dmath::atan2(q[1], q[0]);
            let bright = sunk > 0.0 || dmath::cos(2.0 * (ang - run * 2.0)) > -0.2;
            let hot = mix(foe, [255.0; 3], if flash > 0.3 { 0.7 } else { 0.0 });
            // a hard line with ink on both sides, and one more, thrown off as it locks
            if d.abs() < LINE {
                *v = mix(*v, if bright { hot } else { mix(foe, INK, 0.45) }, k);
            } else if d.abs() < LINE + EDGE {
                *v = mix(*v, INK, 0.7 * k);
            }
            let out = 0.28 * (1.0 - flash);
            if flash > 0.0 && (d - out).abs() < 0.6 * LINE {
                *v = mix(*v, foe, k);
            }
        }
        sdf
    }
}

/// A slab at the door: up between the balls, and down again.
#[derive(Clone, Copy, Debug)]
pub struct Door {
    pub t: f64,
    foot: W2,
    way: W2,
    w: f64,
    h: f64,
    down: f64,
}

impl Door {
    /// Out of a `gs_door`.
    pub fn read(e: &Event) -> Door {
        Door {
            t: e.t,
            foot: [e.f(3), e.f(4)],
            way: [e.f(5), e.f(6)],
            w: e.f(7),
            h: e.f(8),
            down: e.f(9),
        }
    }

    /// Its stone at `t`.
    pub fn stone(&self, t: f64, t_end: f64) -> Option<Stone> {
        let down = self.down.min(t_end);
        if t < self.t || t > down + SINK {
            return None;
        }
        let up = spring(part(self.t - 0.03, self.t + 0.07, t));
        let gone = part(down, down + SINK, t);
        // it rocks as they bounce off it
        let rock = 0.1 * dmath::exp(-9.0 * (t - self.t)) * dmath::sin(34.0 * (t - self.t));
        Some(Stone {
            pose: Pose::upright(self.foot, -(1.0 - up) * self.h - gone * gone * (self.h + 0.2), self.way).tipped(rock),
            w: self.w,
            h: self.h,
            th: thick(true, self.h),
            seed: (self.t * 1000.0) as u64,
            big: false,
            flat: 0.0,
            words: false,
        })
    }

    /// Where it stands, and its middle on the floor's plane.
    pub fn at(&self) -> (W2, f64) {
        (self.foot, self.h)
    }
}

/// Dark cracks running out of an edge (`sdf` the distance from it) round `at`, `far` long.
pub fn cracks(col: &mut [V3], c: &CanvasCtx<'_>, at: W2, sdf: &dyn Fn(W2) -> f64, far: f64, a: f64, seed: u64) {
    if a <= 0.01 || far <= 0.02 {
        return;
    }
    const N: usize = 7;
    for (j, px) in col.iter_mut().enumerate() {
        let q = [c.sxp[j] - at[0], c.szp[j] - at[1]];
        if q[0].abs() > 2.6 || q[1].abs() > 2.6 {
            continue;
        }
        let d = sdf(q);
        if !(0.02..=far).contains(&d) {
            continue;
        }
        let ang = dmath::atan2(q[1], q[0]);
        for i in 0..N {
            let r0 = super::vfx::rnd(seed, i as u64);
            let long = far * (0.45 + 0.55 * super::vfx::rnd(seed, 40 + i as u64));
            let kink = 0.1 * dmath::sin(d * (11.0 + 5.0 * r0) + 6.0 * r0);
            let mid = 2.0 * PI * (i as f64 + 0.7 * r0) / N as f64 + kink;
            let mut e = ang - mid;
            while e > PI {
                e -= 2.0 * PI;
            }
            while e < -PI {
                e += 2.0 * PI;
            }
            let wide = 0.04 * (1.0 - d / long);
            if d < long && (e * len(q)).abs() < wide.max(0.012) {
                *px = mix(*px, INK, a);
            }
        }
    }
}

/// How thick a stone is.
fn thick(big: bool, h: f64) -> f64 {
    if big { 0.2 + 0.1 * h } else { 0.24 }
}

impl Stone {
    /// The stone as a solid, with the enemy's portrait on its back (up, once it has fallen) if it carries one.
    pub fn solid<'a>(&self, carved: Option<(&'a Portrait, V3)>) -> Solid<'a> {
        let faces = plate(&grave(self.w, self.h, DOME), self.th, 0.055);
        let seed = self.seed;
        let (w, h) = (self.w, self.h);
        // a line cut round the face
        let cut = move |q: V3, v: f64| {
            let e = rim(q, w, h);
            if (0.13..0.18).contains(&e) {
                v - 0.3
            } else if (0.18..0.22).contains(&e) {
                v + 0.12
            } else {
                v
            }
        };
        let Some((pic, foe)) = carved else {
            return Solid::new(
                faces,
                self.pose,
                Box::new(move |s: &Spot| {
                    let v = s.bright(seed);
                    s.stone(if s.part == stone::CARVED { cut(s.q, v) } else { v })
                }),
            );
        };
        // the carving stands upright on the screen once the stone lies on its face
        let up = way3([-1.0, -1.0]);
        let right = [1.0, 0.0, 0.0];
        let level = v3::unit([self.pose.x[0], 0.0, self.pose.x[2]]);
        let ahead = v3::cross(level, [0.0, 1.0, 0.0]);
        let own = |d: V3| [-v3::dot(d, level), v3::dot(d, ahead)];
        let (r, u) = (own(right), own(up));
        let (size, mid) = if self.words {
            (0.27 * w.min(h), 0.38 * h)
        } else {
            (0.43 * w.min(h), 0.5 * h)
        };
        Solid::new(
            faces,
            self.pose,
            Box::new(move |s: &Spot| {
                let v = s.bright(seed);
                if s.part != stone::CARVED {
                    return s.stone(v);
                }
                let (x, y) = (-s.q[0], s.q[1] - mid);
                let at = [(x * r[0] + y * r[1]) / size, -(x * u[0] + y * u[1]) / size];
                if let Some(cut) = pic.at(at) {
                    // sunk into the stone: a dark groove round it, the enemy's colour in it
                    return if cut <= portrait::DEEP {
                        s.stone(0.17)
                    } else {
                        s.painted(foe, (0.72 * v + cut).clamp(0.05, 1.0))
                    };
                }
                s.stone(cut(s.q, v))
            }),
        )
    }

    /// Where it stands among the balls: what lies flat is under everything.
    pub fn depth(&self, cam: &Cam) -> f64 {
        let mid = self.pose.world([0.0, 0.5 * self.h, -0.5 * self.th]);
        let foot = self.pose.world([0.0, 0.0, 0.0]);
        let d = cam.depth(&[mid, [foot[0], 0.6, foot[2]]]);
        if self.flat > 0.86 { d[0].max(d[1]) + 1.6 } else { d[1] }
    }
}

/// How far a point of a gravestone's face is from its edge.
fn rim(q: V3, w: f64, h: f64) -> f64 {
    let hw = 0.5 * w;
    let top = (hw * DOME).min(0.8 * h);
    let y = q[1] - (h - top);
    if y <= 0.0 {
        (hw - q[0].abs()).min(q[1])
    } else {
        let r = ((q[0] / hw) * (q[0] / hw) + (y / top) * (y / top)).sqrt();
        (1.0 - r) * hw.min(top)
    }
}
