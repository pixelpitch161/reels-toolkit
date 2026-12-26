//! The enemy's beard: five locks of seven joints hung from the foot of its ball, a chain that is run through the whole
//! fight once ([`Chain`]) and kept frame by frame ([`Shape`]), and how a frame of it is drawn: one inked mass that
//! splits into locks toward its tips.
//!
//! Points are `[x, z, y]`: across the screen, down it toward the camera, and up.

use bf_core::dmath::{self, PI};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::raster::Frame;

use super::cel::{Cel, INK, quad, times};
use super::fire::Flame;
use super::hourglass;
use super::kit::{P2, mix, px, ring, ss, xz};
use super::part::Tug;
use super::vfx::rnd;

const LOCKS: usize = 5;
const JOINTS: usize = 7;
/// Where each lock grows round the foot of the ball, how much of the beard's length it has, how far to the side it
/// hangs, and how wide it is at its root, in pixels.
const ROOT: [f64; LOCKS] = [-0.698, -0.367, 0.0, 0.367, 0.698];
const SHARE: [f64; LOCKS] = [0.70, 0.90, 1.0, 0.86, 0.66];
const SIDE: [f64; LOCKS] = [-0.46, -0.25, 0.0, 0.25, 0.46];
const WIDE: [f64; LOCKS] = [5.2, 6.0, 6.6, 6.0, 5.2];
/// How far from the ball's middle it grows, and no joint comes nearer to the ball's own axis than this.
const RADIUS: f64 = 0.70;
const AXIS: f64 = 0.58;
/// Its weight; a pull down the screen near the floor, which lays it where it can be seen; what the air and the canvas
/// take off its speed; its greatest speed.
const WEIGHT: f64 = 13.0;
const FAN: f64 = 15.0;
const AIR: f64 = 1.6;
const RUB: f64 = 6.0;
const FASTEST: f64 = 9.0;
/// How stiff a lock is, how much the outer locks go along with the middle one, and how much they narrow toward the tip.
const STIFF: f64 = 0.16;
const TOGETHER: f64 = 0.20;
const NARROW: f64 = 0.70;
/// Seconds in which the ball turns round to what holds its beard, and back.
const TURNS: f64 = 0.05;
/// Steps a second, and how often the joints are put right in each.
const STEPS: f64 = 240.0;
const ROUNDS: usize = 6;
/// It lies this high over the floor, and never further out than this on the ring's own two axes (the apron's edge).
const LIES: f64 = 0.04;
const EDGE: f64 = 3.45;
/// The enemy is somewhere else (not on its way there) when it goes this many units in a second.
const JUMP: f64 = 24.0;
/// Its length at an age, both in order.
const GROWTH: [[f64; 2]; 7] = [
    [4.0, 0.0],
    [8.0, 0.22],
    [14.0, 0.46],
    [36.0, 0.90],
    [60.0, 1.32],
    [85.0, 1.75],
    [100.0, 2.05],
];
/// Shorter than this it is stubble.
pub(super) const STUBBLE: f64 = 0.10;
/// How far each lock reaches once it is torn.
const TORN: [f64; LOCKS] = [0.74, 1.0, 0.66, 0.90, 0.58];

/// `table` (rows of `[x, y]`, `x` rising) at `x`.
pub(super) fn table(table: &[[f64; 2]], x: f64) -> f64 {
    let i = table.partition_point(|r| r[0] <= x);
    if i == 0 {
        return table[0][1];
    }
    if i == table.len() {
        return table[i - 1][1];
    }
    let (a, b) = (table[i - 1], table[i]);
    a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0])
}

/// How long the beard of an enemy of `age` is, in units.
pub(super) fn grown(age: f64) -> f64 {
    table(&GROWTH, age)
}

type Lock = [V3; JOINTS];

/// Where the locks grow on a ball at `c`, squashed `sx` by `sy`, with its chin turned by `turn` from the camera.
fn roots(c: V3, [sx, sy]: [f64; 2], turn: f64) -> [V3; LOCKS] {
    let (ts, tk) = (dmath::sin(turn), dmath::cos(turn));
    ROOT.map(|a| {
        let (s, k) = (dmath::sin(a), dmath::cos(a) * 0.848);
        [
            c[0] + RADIUS * sx * (s * tk + k * ts),
            c[1] + RADIUS * sy * (k * tk - s * ts),
            c[2] - RADIUS * sy * 0.625 * k,
        ]
    })
}

fn add(a: V3, b: V3, s: f64) -> V3 {
    [a[0] + b[0] * s, a[1] + b[1] * s, a[2] + b[2] * s]
}

fn length(v: V3) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// What moves it in a frame of the recording: where the enemy's ball is and how it is squashed, how long the beard
/// wants to be, and what the fight does to it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pull {
    pub at: V3,
    pub squash: [f64; 2],
    pub length: f64,
    /// More of the air's drag, a second.
    pub calm: f64,
    pub tug: Tug,
}

/// The beard at a frame of the recording.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shape {
    /// The ball it hung from.
    pub at: V3,
    joints: [[[f32; 3]; JOINTS]; LOCKS],
    pub length: f64,
    tug: Tug,
}

/// The chain as it is run through the fight.
pub(super) struct Chain {
    at: V3,
    squash: [f64; 2],
    length: f64,
    /// How far its chin is turned from the camera: a beard that is held turns the ball round to it.
    turn: f64,
    p: [Lock; LOCKS],
    v: [Lock; LOCKS],
}

impl Chain {
    /// Hung on the ball at the fight's start.
    pub fn new(start: &Pull) -> Chain {
        let p = roots(start.at, start.squash, 0.0)
            .map(|r| std::array::from_fn(|j| [r[0], r[1] + 0.01 * j as f64, (r[2] - 0.01 * j as f64).max(LIES)]));
        Chain {
            at: start.at,
            squash: start.squash,
            length: start.length,
            turn: 0.0,
            p,
            v: [[[0.0; 3]; JOINTS]; LOCKS],
        }
    }

    /// Runs it for `dt` seconds, to `to`, and says how it is then.
    pub fn run(&mut self, to: &Pull, dt: f64) -> Shape {
        let way = add(to.at, self.at, -1.0);
        if length([way[0], way[1], 0.0]) > JUMP * dt {
            // it did not go there: it is there, and its beard with it
            for q in self.p.iter_mut().flatten() {
                *q = add(*q, way, 1.0);
            }
            self.at = to.at;
        }
        let n = (dt * STEPS).round().max(1.0);
        let (from, squash, len) = (self.at, self.squash, self.length);
        let face = to.tug.pin.map_or(0.0, |p| {
            dmath::atan2(p[0] - to.at[0], p[1] - to.at[1]) * ss(0.0, 0.5, to.tug.taut)
        });
        let spin = (face - self.turn) * (1.0 - dmath::exp(-dt / TURNS)) / n;
        for i in 0..n as usize {
            let u = (i + 1) as f64 / n;
            let c = add(from, add(to.at, from, -1.0), u);
            let s = [0, 1].map(|j| squash[j] + (to.squash[j] - squash[j]) * u);
            self.length = len + (to.length - len) * u;
            self.turn += spin;
            self.step(roots(c, s, self.turn), c, to, dt / n);
        }
        (self.at, self.squash) = (to.at, to.squash);
        Shape {
            at: to.at,
            joints: self.p.map(|l| l.map(|q| q.map(|v| v as f32))),
            length: self.length,
            tug: to.tug,
        }
    }

    /// One step of `h` seconds with its roots at `root` on the ball at `c`.
    fn step(&mut self, root: [V3; LOCKS], c: V3, to: &Pull, h: f64) {
        let tug = &to.tug;
        let rest = SHARE.map(|s| (s * self.length / (JOINTS - 1) as f64).max(1e-4));
        let (air, rub) = (dmath::exp(-(AIR + to.calm) * h), dmath::exp(-RUB * h));
        let was = self.p;
        for (p, v) in self.p.iter_mut().flatten().zip(self.v.iter_mut().flatten()) {
            let low = tug.ground(p[0], p[1]) + LIES;
            v[2] -= WEIGHT * h;
            if p[2] < low + 0.35 {
                // (none left at the apron's edge)
                let r = ring(p[0], p[1]);
                let room = EDGE - r[0].abs().max(r[1].abs());
                v[1] += FAN * (room / 0.5).clamp(0.0, 1.0) * h;
            }
            *v = add(*v, tug.wind, h).map(|a| a * air);
            if p[2] <= low + 0.03 {
                v[0] *= rub;
                v[1] *= rub;
            }
            *p = add(*p, *v, h);
        }
        for _ in 0..ROUNDS {
            for (i, lock) in self.p.iter_mut().enumerate() {
                lock[0] = root[i];
                for j in 1..JOINTS {
                    let d = add(lock[j], lock[j - 1], -1.0);
                    let l = length(d) + 1e-9;
                    let e = (l - rest[i]) / l;
                    if j == 1 {
                        lock[1] = add(lock[1], d, -e);
                    } else {
                        lock[j - 1] = add(lock[j - 1], d, 0.5 * e);
                        lock[j] = add(lock[j], d, -0.5 * e);
                    }
                }
                // it does not fold back on itself
                for j in 2..JOINTS {
                    let e: V3 = std::array::from_fn(|k| (2.0 * lock[j - 1][k] - lock[j - 2][k] - lock[j][k]) * STIFF);
                    lock[j] = add(lock[j], e, 1.0);
                    lock[j - 1] = add(lock[j - 1], e, -0.5);
                }
                for p in &mut lock[1..] {
                    if tug.pin.is_none() && p[2] < c[2] + 0.25 {
                        let d = [p[0] - c[0], p[1] - c[1]];
                        let l = (d[0] * d[0] + d[1] * d[1]).sqrt() + 1e-9;
                        if l < AXIS {
                            (p[0], p[1]) = (c[0] + d[0] / l * AXIS, c[1] + d[1] / l * AXIS);
                        }
                    }
                    let r = ring(p[0], p[1]);
                    if r[0].abs() > EDGE || r[1].abs() > EDGE {
                        [p[0], p[1]] = xz(r.map(|v| v.clamp(-EDGE, EDGE)));
                    }
                    if let Some(turn) = tug.flask {
                        [p[0], p[1]] = hourglass::inside(turn, [p[0], p[1]]);
                    }
                    p[2] = p[2].max(tug.ground(p[0], p[1]) + LIES);
                }
                if let Some(pin) = tug.pin {
                    lock[JOINTS - 1] = add(pin, [SIDE[i] * 0.10, 0.0, 0.0], 1.0);
                }
            }
        }
        self.together(rest);
        for (i, lock) in self.p.iter_mut().enumerate() {
            lock[0] = root[i];
            if let Some(pin) = tug.pin {
                // drawn out to a straight line
                for (j, p) in lock.iter_mut().enumerate() {
                    let line = add(root[i], add(pin, root[i], -1.0), j as f64 / (JOINTS - 1) as f64);
                    *p = add(*p, add(line, *p, -1.0), tug.taut * tug.taut);
                }
            }
        }
        for ((p, v), q) in self
            .p
            .iter()
            .flatten()
            .zip(self.v.iter_mut().flatten())
            .zip(was.iter().flatten())
        {
            *v = std::array::from_fn(|k| ((p[k] - q[k]) / h).clamp(-FASTEST, FASTEST));
        }
    }

    /// The outer locks go along with the middle one, each on its own side of it.
    fn together(&mut self, rest: [f64; LOCKS]) {
        let mid = self.p[2];
        let mut side = [[0.0; 2]; JOINTS];
        for j in 1..JOINTS {
            let d = add(mid[j], mid[j - 1], -1.0);
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt() + 1e-6;
            side[j] = [d[1] / l, -d[0] / l];
        }
        side[0] = side[1];
        let across = add(self.p[4][0], self.p[0][0], -1.0);
        let turn = if side[1][0] * across[0] + side[1][1] * across[1] < 0.0 {
            -1.0
        } else {
            1.0
        };
        let whole = rest[2] * (JOINTS - 1) as f64;
        for i in [0, 1, 3, 4] {
            for j in 1..JOINTS {
                let along = j as f64 * rest[i];
                let at = (along / rest[2]).min((JOINTS - 1) as f64);
                let a = (at as usize).min(JOINTS - 2);
                let k = at - a as f64;
                let off = SIDE[i] * (1.0 - NARROW * along / whole) * turn;
                let mut to = add(mid[a], add(mid[a + 1], mid[a], -1.0), k);
                for (q, to) in to.iter_mut().take(2).enumerate() {
                    *to += off * (side[a][q] + (side[a + 1][q] - side[a][q]) * k);
                }
                self.p[i][j] = add(self.p[i][j], add(to, self.p[i][j], -1.0), TOGETHER);
            }
        }
    }
}

// ------------------------------------------------------------------ how it is drawn

/// Points along a drawn lock.
const DRAWN: usize = 16;
/// The way to the light on the screen: up on the left.
const LIGHT: P2 = (-0.8, -0.6);
/// Its colours when it comes, in the middle of life and when it is white: lit, half lit, dark, the partings.
const TONES: [[V3; 4]; 3] = [
    [
        [158.0, 138.0, 122.0],
        [126.0, 108.0, 98.0],
        [92.0, 78.0, 76.0],
        [62.0, 50.0, 54.0],
    ],
    [
        [204.0, 198.0, 198.0],
        [156.0, 152.0, 164.0],
        [112.0, 110.0, 130.0],
        [78.0, 76.0, 98.0],
    ],
    [
        [240.0, 234.0, 222.0],
        [188.0, 188.0, 206.0],
        [132.0, 136.0, 166.0],
        [88.0, 90.0, 124.0],
    ],
];
const TONED: [f64; 3] = [8.0, 40.0, 62.0];
const TAN: V3 = [168.0, 112.0, 66.0];
const CHAR: [V3; 2] = [[46.0, 32.0, 32.0], [74.0, 54.0, 50.0]];
const EMBER: V3 = [255.0, 150.0, 40.0];
const SAND: [V3; 2] = [[226.0, 176.0, 84.0], [255.0, 226.0, 150.0]];
const SHADOW: V3 = [14.0, 8.0, 30.0];

/// Its colours at an age.
fn tones(age: f64) -> [V3; 4] {
    let a = ss(TONED[0], TONED[1], age);
    let b = ((age - TONED[1]) / (TONED[2] - TONED[1])).clamp(0.0, 1.0);
    std::array::from_fn(|i| mix(mix(TONES[0][i], TONES[1][i], a), TONES[2][i], b))
}

/// One lock on the screen: its middle line, the way across it, its half width.
struct Strip {
    c: [P2; DRAWN],
    n: [P2; DRAWN],
    w: [f64; DRAWN],
}

/// What a pixel of it is: how far along its lock, how far across it (-1 to 1, 1 toward the light), which lock.
#[derive(Clone, Copy)]
struct Hair {
    u: f64,
    v: f64,
    lock: usize,
}

/// How a frame draws it.
pub(super) struct Drawn {
    /// The enemy's age.
    pub age: f64,
    /// The light on it.
    pub light: V3,
    /// Where the ball is now (it may be drawn higher or lower than the chain had it), and how much of the beard is
    /// left.
    pub at: V3,
    pub left: f64,
    /// The frame's time, for what trembles and glows.
    pub t: f64,
}

/// The smooth curve through `p` at `u` (0 to 1).
fn curve(p: &[P2; JOINTS], u: f64) -> P2 {
    let s = (u * (JOINTS - 1) as f64).min(JOINTS as f64 - 1.001);
    let (i, f) = (s as usize, s - s.floor());
    let at = |k: i64| p[(i as i64 + k).clamp(0, JOINTS as i64 - 1) as usize];
    let (a, b, c, d) = (at(-1), at(0), at(1), at(2));
    let one = |a: f64, b: f64, c: f64, d: f64| {
        0.5 * (2.0 * b
            + (c - a) * f
            + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f
            + (3.0 * b - a - 3.0 * c + d) * f * f * f)
    };
    (one(a.0, b.0, c.0, d.0), one(a.1, b.1, c.1, d.1))
}

impl Shape {
    /// The joints as they are drawn with the ball at `d.at` and `d.left` of the length.
    fn joints(&self, d: &Drawn) -> [Lock; LOCKS] {
        let off = add(d.at, self.at, -1.0);
        std::array::from_fn(|i| {
            let whole = self.joints[i].map(|q| q.map(f64::from));
            std::array::from_fn(|j| {
                let s = j as f64 * d.left.clamp(0.0, 1.0);
                let a = (s as usize).min(JOINTS - 2);
                let q = add(whole[a], add(whole[a + 1], whole[a], -1.0), s - a as f64);
                // the roots go with the ball, the tips stay behind
                let q = add(q, off, 1.0 - 0.6 * s / (JOINTS - 1) as f64);
                [q[0], q[1], q[2].max(self.tug.ground(q[0], q[1]) + LIES)]
            })
        })
    }

    /// Whether it lies over the front of its own ball: flung up there by a stop.
    pub fn slaps(&self, d: &Drawn) -> bool {
        let tip = self.joints(d)[2][JOINTS - 1];
        tip[2] > d.at[2] + 0.40 && tip[1] > d.at[1] + 0.2
    }

    /// Its locks on the screen: standing (`None`), or their shadow on the canvas.
    fn strips(&self, cam: &Cam, d: &Drawn, shadow: bool) -> [Strip; LOCKS] {
        let len = self.length * d.left;
        let fat = table(&[[0.1, 0.62], [0.35, 0.82], [0.75, 1.0], [1.6, 1.12]], len) * (1.0 - 0.38 * self.tug.taut);
        let shake = if self.tug.taut > 0.9 {
            2.0 * dmath::sin(d.t * 2.0 * PI * 27.0)
        } else {
            0.0
        };
        let joints = self.joints(d);
        std::array::from_fn(|i| {
            let p = joints[i].map(|q| {
                if shadow {
                    px(
                        cam,
                        q[0] + 0.05 + 0.12 * q[2],
                        q[1] + 0.10 + 0.08 * q[2],
                        self.tug.ground(q[0], q[1]),
                    )
                    .0
                } else {
                    px(cam, q[0], q[1], q[2]).0
                }
            });
            let end = 1.0 - (1.0 - TORN[i]) * self.tug.torn;
            let u = |j: usize| end * j as f64 / (DRAWN - 1) as f64;
            let mut c: [P2; DRAWN] = std::array::from_fn(|j| curve(&p, u(j)));
            let n: [P2; DRAWN] = std::array::from_fn(|j| {
                let (a, b) = (c[j.saturating_sub(1)], c[(j + 1).min(DRAWN - 1)]);
                let l = dmath::hypot(b.0 - a.0, b.1 - a.1) + 1e-6;
                let n = (-(b.1 - a.1) / l, (b.0 - a.0) / l);
                if n.0 * LIGHT.0 + n.1 * LIGHT.1 < 0.0 {
                    (-n.0, -n.1)
                } else {
                    n
                }
            });
            let w = std::array::from_fn(|j| {
                let u = u(j);
                let k = i as f64;
                let whole = (1.0 - dmath::pow(u, 1.9))
                    * (1.0 + 0.16 * dmath::sin(3.1 * u) + 0.10 * dmath::sin(15.0 * u + 2.1 * k) * u);
                let torn = (1.0 - 0.42 * u / end) * (1.0 + 0.12 * dmath::sin(17.0 * u + 2.1 * k));
                let neck = if j == 0 { 0.78 } else { 1.0 };
                WIDE[i] * fat * neck * (whole + (torn - whole) * self.tug.torn) + 0.6
            });
            for (j, c) in c.iter_mut().enumerate() {
                let s = shake * dmath::sin(PI * u(j));
                *c = (c.0 + n[j].0 * s, c.1 + n[j].1 * s);
            }
            Strip { c, n, w }
        })
    }

    /// Every pixel of it.
    fn hairs(strips: &[Strip; LOCKS], win: &Cel) -> Vec<Option<Hair>> {
        let mut out: Vec<Option<Hair>> = vec![None; (win.w * win.h) as usize];
        let mut put = |x: i64, y: i64, h: Hair| {
            let (a, b) = (x - win.x0, y - win.y0);
            if a >= 0 && b >= 0 && a < win.w && b < win.h {
                out[(b * win.w + a) as usize] = Some(h);
            }
        };
        let u = |j: usize| j as f64 / (DRAWN - 1) as f64;
        // near the roots they are one, webbed from lock to lock
        for i in 1..LOCKS {
            let (a, b) = (&strips[i - 1], &strips[i]);
            for j in 0..DRAWN * 9 / 16 {
                let p = [a.c[j], b.c[j], b.c[j + 1], a.c[j + 1]];
                let q = [[u(j)], [u(j)], [u(j + 1)], [u(j + 1)]];
                quad(p, q, &mut |x, y, [u]| put(x, y, Hair { u, v: 0.0, lock: i }));
            }
        }
        for i in [0, 4, 1, 3, 2] {
            let s = &strips[i];
            let edge = |j: usize, k: f64| (s.c[j].0 + s.n[j].0 * s.w[j] * k, s.c[j].1 + s.n[j].1 * s.w[j] * k);
            for j in 0..DRAWN - 1 {
                let p = [edge(j, 1.0), edge(j, -1.0), edge(j + 1, -1.0), edge(j + 1, 1.0)];
                let q = [[u(j), 1.0], [u(j), -1.0], [u(j + 1), -1.0], [u(j + 1), 1.0]];
                quad(p, q, &mut |x, y, [u, v]| put(x, y, Hair { u, v, lock: i }));
            }
        }
        out
    }

    /// Its shadow on the canvas.
    pub fn shade(&self, cam: &Cam, d: &Drawn, arr: &mut Img<f32>) {
        if self.length * d.left < STUBBLE {
            return;
        }
        let strips = self.strips(cam, d, true);
        let win = Cel::round(strips.iter().flat_map(|s| s.c), 9.0);
        let hairs = Self::hairs(&strips, &win);
        for ((x, y), _) in win.cells().zip(hairs).filter(|(_, h)| h.is_some()) {
            for (v, s) in arr.px_mut(x as usize, y as usize).iter_mut().zip(SHADOW) {
                *v = (f64::from(*v) * 0.58 + s * 0.42) as f32;
            }
        }
    }

    /// Draws it, `z` deep; `rim` is where the ball's middle is on the screen and its radius there.
    pub fn draw(&self, cam: &Cam, d: &Drawn, rim: (P2, f64), fr: &mut Frame, z: f64) {
        let [lit, half, dark, part] = tones(d.age);
        let len = self.length * d.left;
        if len < STUBBLE {
            self.stubble(len, rim, [half, dark].map(|c| times(c, d.light)), fr, z);
            return;
        }
        let strips = self.strips(cam, d, false);
        let mut cel = Cel::round(strips.iter().flat_map(|s| s.c), 10.0);
        let hairs = Self::hairs(&strips, &cel);
        let hair = |x: i64, y: i64| {
            let (a, b) = (x - cel.x0, y - cel.y0);
            (a >= 0 && b >= 0 && a < cel.w && b < cel.h)
                .then(|| hairs[(b * cel.w + a) as usize])
                .flatten()
        };
        let mut out = Vec::new();
        let long = 36.0 * len;
        // where it burnt off it glows, less and less
        let glows = if self.tug.alight > 0.0 { 0.45 } else { 0.86 };
        for (x, y) in cel.cells() {
            let Some(h) = hair(x, y) else { continue };
            let mut c = if h.v > 0.0 { lit } else { half };
            if (-0.58..-0.36).contains(&h.v) && (0.2..0.8).contains(&h.u) && len > 0.3 {
                c = dark;
            }
            let other = |x, y| hair(x, y).is_some_and(|q| q.lock != h.lock);
            if h.u > 0.13 && (other(x - 1, y) || other(x, y - 1)) {
                c = part;
            }
            // in the ball's own shade
            if h.u * long < 3.2 {
                c = mix(c, dark, 0.62);
            }
            let lock = h.lock as u64;
            let cell = lock * 9973 + ((h.u * long / 1.7) as u64) * 131 + ((h.v + 1.0) * 3.0) as u64;
            if self.tug.burnt > 0.0 {
                let edge = 1.0 - self.tug.burnt;
                let s = h.u + 0.22 * (rnd(71, lock * 57 + ((h.u * long / 3.5) as u64) * 7 + (h.v > 0.0) as u64) - 0.5);
                if s > edge {
                    c = mix(CHAR[0], CHAR[1], rnd(72, cell));
                } else if s > edge - 0.16 {
                    c = mix(c, TAN, 0.72);
                }
                if (s - edge).abs() < 0.05 && rnd(73, cell * 61 + (d.t * 12.0) as u64) > glows {
                    out.push((x, y, EMBER));
                    continue;
                }
            }
            if self.tug.sandy > 0.0 {
                let g = rnd(74, cell);
                if g < 0.36 * self.tug.sandy * (h.u + 0.35).min(1.0) {
                    c = SAND[0];
                } else if g > 1.0 - 0.12 * self.tug.sandy {
                    c = SAND[1];
                }
            }
            out.push((x, y, times(c, d.light)));
        }
        for (x, y, c) in out {
            cel.put(x, y, c);
        }
        cel.ink(INK);
        cel.lay(fr, z);
        // the tips of the three middle locks burn, blown back the way they trail
        for (i, big) in [(1, 1.0), (2, 1.2), (3, 0.8)] {
            let (root, at) = (strips[i].c[0], strips[i].c[DRAWN - 1]);
            Flame {
                at,
                size: self.tug.alight * big,
                lean: (0.4 * (at.0 - root.0).clamp(-32.0, 32.0), 0.0),
                seed: 20.0 + i as f64,
            }
            .draw(d.t, fr, z);
        }
    }

    /// The first days of it: grey dashes under the rim.
    fn stubble(&self, len: f64, (c, r): (P2, f64), tones: [V3; 2], fr: &mut Frame, z: f64) {
        if len < 0.02 {
            return;
        }
        for i in 0..11 {
            let a = 0.17 * (f64::from(i) - 5.0);
            let (s, k) = (dmath::sin(a), dmath::cos(a));
            let far = r + 2.5 + 26.0 * len + f64::from(i % 2);
            let mut q = r + 1.0;
            while q < far {
                let at = (c.0 + s * q, c.1 + k * q);
                super::cel::set(fr, at.0.floor() as i64, at.1.floor() as i64, tones[(i % 2) as usize], z);
                q += 1.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pull(at: V3, length: f64) -> Pull {
        Pull {
            at,
            squash: [1.0; 2],
            length,
            calm: 0.0,
            tug: Tug::default(),
        }
    }

    #[test]
    fn it_grows_with_age() {
        assert_eq!(grown(0.0), 0.0);
        assert!((1..=100).all(|a| grown(f64::from(a)) >= grown(f64::from(a - 1))));
        assert_eq!(grown(100.0), 2.05);
    }

    /// Flung through the ring from rope to rope it stays whole, over the floor and on the apron.
    #[test]
    fn it_holds_together_when_it_is_flung() {
        let mut p = pull([0.0, 0.0, 0.6], 1.8);
        let mut chain = Chain::new(&p);
        for i in 0..300 {
            let a = 0.14 * f64::from(i);
            let r = [2.4 * dmath::sin(a), 2.4 * dmath::cos(0.7 * a)];
            let c = xz(r);
            p.at = [c[0], c[1], 0.6 + 0.5 * dmath::sin(3.0 * a).max(0.0)];
            let s = chain.run(&p, 1.0 / 30.0);
            for (lock, share) in s.joints.iter().zip(SHARE) {
                for q in lock {
                    assert!(q.iter().all(|v| v.is_finite()));
                    assert!(q[2] > 0.0, "{q:?}");
                    let r = ring(f64::from(q[0]), f64::from(q[1]));
                    assert!(r[0].abs() < EDGE + 0.1 && r[1].abs() < EDGE + 0.1, "{r:?}");
                }
                let long: f64 = lock
                    .windows(2)
                    .map(|w| length(std::array::from_fn(|k| f64::from(w[1][k] - w[0][k]))))
                    .sum();
                assert!(long < 1.45 * 1.8 * share, "{long} for {share}");
            }
        }
    }

    /// Held by its tip it is a straight line to there.
    #[test]
    fn a_taut_beard_is_a_line_to_what_holds_it() {
        let mut p = pull([0.0, 0.0, 0.6], 1.5);
        let mut chain = Chain::new(&p);
        let pin = [1.6, -1.2, 0.6];
        (p.tug.pin, p.tug.taut) = (Some(pin), 1.0);
        let s = (0..20).map(|_| chain.run(&p, 1.0 / 30.0)).last().unwrap();
        let mid = s.joints[2].map(|q| q.map(f64::from));
        assert!(length(add(mid[JOINTS - 1], pin, -1.0)) < 0.05);
        let half = add(mid[0], add(pin, mid[0], -1.0), 0.5);
        assert!(length(add(mid[JOINTS / 2], half, -1.0)) < 0.05);
        // the ball has turned its chin to it
        assert!(mid[0][0] > 0.2 && mid[0][1] < 0.0, "{:?}", mid[0]);
    }
}
