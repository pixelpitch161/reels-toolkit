//! DO NOT FEED (`bf_sim::brain::tenor::bread`) in the picture: the bread flies, and lands on the enemy's head with a
//! flop. A neck comes up behind the far ropes and looks at it. Then three, eight, twenty. Nothing moves. One crumb falls;
//! and all of them come at once, over the ropes from every side, onto the enemy. A HONK, and they are gone; and one
//! gosling comes back alone for the last crumb.
//!
//! Everything is worked out from the fight's events once ([`Feed::read`]); a frame only asks for its time.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::Cam;
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, AP, R_BALL as R};

use super::flock::{Chick, Face, Mood, Small, goose_small, gosling, neck_only};
use super::ink::{OUT, P2, add, dice, dir, flat, lerp, mul, smooth, sub, turned};
use super::kids::KID;
use super::loot::{Thing, chips};
use super::scene::{Fluff, Path, Prop, W2, clock, depth, gap, mid, mine, plus, scale, screen, shade};
use super::track::Track;
use crate::fighters::sarrusophone::canvas::{Canvas, Rgb};

/// How many necks are up at the beats 1, 2, 3 and 4, the first time and later.
const NECKS: [[usize; 4]; 2] = [[1, 3, 8, 20], [2, 5, 12, 26]];
/// How many come from outside the near ropes, and how many of them all find room on the enemy.
const NEAR: usize = 6;
/// Beats after they go that the gosling is gone.
const AFTER: f64 = 3.4;
/// How many pecks the bread stands.
const WHOLE: usize = 7;
/// The crumb of a loaf: lit, shade.
const CRUMB: [Rgb; 2] = [[255, 226, 158], [206, 142, 70]];
/// The places in the heap: px from the ball's middle at size 1, and whether it is before the ball. The first ones fill
/// up first; the ball's middle stays free.
const HEAP: [(f64, f64, bool); 18] = [
    (-33.0, 9.0, true),
    (34.0, 6.0, true),
    (-2.0, -31.0, false),
    (20.0, 25.0, true),
    (-20.0, 24.0, true),
    (-25.0, -17.0, false),
    (25.0, -18.0, false),
    (-49.0, -5.0, true),
    (50.0, -4.0, true),
    (1.0, 33.0, true),
    (-43.0, 25.0, true),
    (43.0, 26.0, true),
    (-14.0, -40.0, false),
    (15.0, -41.0, false),
    (-60.0, 12.0, true),
    (61.0, 14.0, true),
    (-24.0, 41.0, true),
    (26.0, 42.0, true),
];

/// A neck behind the far ropes.
#[derive(Clone, Copy, Debug)]
struct Neck {
    /// Where along the far edge: 0 the left corner, 0.5 the far one, 1 the right one.
    u: f64,
    /// How far it comes out over the edge, px at size 1.
    up: f64,
    s: f64,
    /// When it rises.
    t: f64,
    /// How long it takes to follow the bread with its eyes, seconds.
    slow: f64,
    /// The one behind the sign.
    first: bool,
    seed: u64,
}

/// A goose of the flock.
#[derive(Clone, Copy, Debug)]
struct Goose {
    /// From behind the far edge there, or from this place on the screen outside the near ropes.
    from: Result<usize, P2>,
    /// Off, there, and off again.
    t0: f64,
    t1: f64,
    t2: f64,
    /// Its place in the heap.
    at: (P2, bool),
    seed: u64,
    s: f64,
}

/// One time the goose throws bread.
#[derive(Clone, Debug)]
struct Loaf {
    n: usize,
    thing: Thing,
    beat: f64,
    /// The goose has the bread, lets go of it (beat 0), and it lands.
    seen: f64,
    t0: f64,
    lands: f64,
    from: W2,
    /// Its beak then, px from its ball's middle at size 1.
    beak: P2,
    /// The crumb falls, they come, they go, the last crumb.
    crumb: f64,
    flood: f64,
    scatter: f64,
    last: f64,
    /// When the K.O. ends it all, if it does.
    stop: f64,
    pecks: Vec<(f64, W2)>,
    necks: Vec<Neck>,
    geese: Vec<Goose>,
    /// The gosling's way in and out.
    way: (W2, W2),
}

/// All the bread of the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Feed {
    k: usize,
    loaves: Vec<Loaf>,
    fluffs: Vec<Fluff>,
    foe: Path,
}

/// The far edge of the ring's floor at `u` (0 the left corner, 0.5 the far one, 1 the right one), `e` from its middle.
fn far_edge(u: f64, e: f64) -> W2 {
    if u < 0.5 {
        [-e, e * (1.0 - 4.0 * u)]
    } else {
        [e * (4.0 * u - 3.0), -e]
    }
}

/// The necks: when `beats` come, `n` of them at each.
fn necks(n: [usize; 4], t0: f64, beat: f64, sign: f64, seed: u64) -> Vec<Neck> {
    let all = n[3];
    // places all along the edge, but for the corner post; no two gaps alike
    let mut places: Vec<f64> = (0..all)
        .map(|i| {
            let u = (i as f64 + 0.5 + 0.55 * (dice(seed, i as u64) - 0.5)) / all as f64;
            0.02 + 0.96 * if u < 0.5 { u * 0.955 } else { 1.0 - (1.0 - u) * 0.955 }
        })
        .collect();
    // the first is the one behind the sign, the next are far apart, then they fill up
    let mut out: Vec<Neck> = Vec::new();
    while !places.is_empty() {
        let i = out.len();
        let far = |u: f64| {
            let near = out.iter().map(|q: &Neck| (q.u - u).abs()).fold(1.0, f64::min);
            near + 0.08 * dice(seed + 7, (u * 1e4) as u64)
        };
        let best = (0..places.len())
            .max_by(|&a, &b| {
                let f = |j: usize| {
                    if i == 0 {
                        -(places[j] - sign).abs()
                    } else {
                        far(places[j])
                    }
                };
                f(a).total_cmp(&f(b))
            })
            .unwrap_or(0);
        let u = places.swap_remove(best);
        let wave = n.iter().position(|&m| i < m).unwrap_or(3);
        let first = if wave == 0 { 0 } else { n[wave - 1] };
        let r = |j: u64| dice(seed + 31, 9 * i as u64 + j);
        let late = 0.30 * (i - first) as f64 / (n[wave] - first) as f64;
        out.push(Neck {
            u,
            // most of them middling, some just their eyes over the edge, some far too long
            up: match (i, (r(0) * 5.0) as u32) {
                (0, _) => 66.0,
                (_, 0) => 27.0 + 6.0 * r(4),
                (_, 4) => 70.0 + 12.0 * r(4),
                _ => 40.0 + 20.0 * r(4),
            },
            s: 0.80 + 0.40 * r(1),
            t: t0 + (wave as f64 + 1.0 + late) * beat,
            slow: 0.05 + 0.10 * r(2),
            first: i == 0,
            seed: seed * 64 + i as u64,
        });
    }
    out
}

impl Loaf {
    /// The time that counts for what happens until `end`: it never gets past the K.O.
    fn cut(&self, t: f64) -> f64 {
        t.min(self.stop)
    }

    /// Whether anything of it is to be seen at `t`.
    fn on(&self, t: f64) -> bool {
        t >= self.seen && t < self.stop.min(self.last) + AFTER * self.beat
    }

    /// Where the bread is on the screen at `t`, how it is turned and squashed. (It rides on the enemy's head.)
    fn bread(&self, cam: &Cam, foe: &Path, t: f64) -> (P2, f64, f64) {
        let (q, up) = foe.at(t);
        let c = screen(cam, q, R + up);
        let s = scale(cam, q, R);
        let rest = if self.thing == Thing::Bread { 0.20 } else { 0.10 };
        let top = add(c, mul((1.0, if self.thing == Thing::Bread { -33.0 } else { -29.0 }), s));
        if t < self.lands {
            let u = ((t - self.t0) / (self.lands - self.t0)).clamp(0.0, 1.0);
            let me = screen(cam, self.from, R);
            let k = scale(cam, self.from, R);
            let side = if self.beak.0 >= 0.0 { 1.0 } else { -1.0 };
            let from = add(me, mul(add(self.beak, (side * 9.0, -6.0)), k));
            let at = (
                lerp(from.0, top.0, u),
                lerp(from.1, top.1, u) - 62.0 * 4.0 * u * (1.0 - u),
            );
            let turns = if self.thing == Thing::Bread { 2.0 } else { 1.0 };
            return (at, rest - side * TAU * turns * (1.0 - u), 1.0);
        }
        // it leans back when the ball runs, and rocks once it has landed
        let a = t - self.lands;
        let was = screen(cam, foe.at(t - 0.07).0, R);
        let lag = ((was.0 - c.0) / 30.0).clamp(-0.5, 0.5);
        let rock = 0.32 * dmath::exp(-a * 7.0) * dmath::sin(a * 26.0);
        let squash = 1.0 + 0.55 * dmath::exp(-a * 13.0) * dmath::cos(a * 38.0);
        (add(top, (-lag * 6.0 * s, 0.0)), rest + lag * 0.5 + rock, squash)
    }

    /// Where the crumb is that falls.
    fn falling(&self, cam: &Cam, foe: &Path, t: f64) -> P2 {
        let u = ((t - self.crumb) / (self.flood - self.crumb)).clamp(0.0, 1.0);
        let (at, ..) = self.bread(cam, foe, self.crumb);
        let floor = screen(cam, plus(foe.at(self.crumb).0, [0.35, 0.35], 1.0), 0.0);
        let x = at.0 + 15.0 + 9.0 * u + 2.5 * dmath::sin(u * 9.0);
        (x, lerp(at.1 + 2.0, floor.1 - 4.0, u * lerp(0.6, 1.0, u)))
    }

    /// What they all look at.
    fn target(&self, cam: &Cam, foe: &Path, t: f64) -> P2 {
        if t >= self.crumb && t < self.flood + 0.3 * self.beat {
            self.falling(cam, foe, t)
        } else {
            self.bread(cam, foe, t.max(self.lands)).0
        }
    }

    /// When goose `n` of the necks goes over the ropes, if it ever does.
    fn leaves(&self, n: usize) -> f64 {
        self.geese
            .iter()
            .find(|g| g.from == Ok(n))
            .map_or(f64::INFINITY, |g| g.t0)
    }

    /// The head of a neck at `t`: the middle of its skull, its foot, its size.
    fn head(&self, cam: &Cam, foe: &Path, q: &Neck, t: f64) -> (P2, P2, f64) {
        let e = far_edge(q.u, AP + 0.03);
        let foot = screen(cam, e, 0.0);
        let s = q.s * scale(cam, e, R);
        let a = t - q.t;
        let mut out = 1.0 - dmath::exp(-a.max(0.0) * 13.0) * dmath::cos(a * 17.0);
        // after the K.O. they all go down again
        if self.stop.is_finite() {
            out *= 1.0 - smooth(self.stop, self.stop + 0.28, t + 0.1 * dice(q.seed, 5));
        }
        let x = (t - self.t0) / self.beat;
        let still = 1.0 - smooth(4.2, 4.6, x);
        let r = |n: u64| dice(q.seed, n);
        let bob = still * 1.6 * dmath::sin(t * (3.0 + 2.0 * r(1)) + 6.0 * r(2));
        // they lean in, slowly
        let eager = smooth(2.5, 5.4, x);
        let to = self.target(cam, foe, t - q.slow);
        let lean = (to.0 - foot.0).clamp(-120.0, 120.0) / 120.0;
        // the first one gives the sign a push
        let push = if q.first {
            1.0 - (((x - 2.95) / 0.22).abs()).min(1.0)
        } else {
            0.0
        };
        let head = (
            foot.0 + (13.0 * (r(3) - 0.5) + lean * (2.0 + 9.0 * eager)) * s,
            foot.1 - (q.up + 4.0 * eager + bob - 20.0 * push) * s * out + 13.0 * (1.0 - out),
        );
        (head, foot, s)
    }

    /// Draws the necks on the floor's picture: the far ropes are painted over them.
    fn draw_necks(&self, cam: &Cam, foe: &Path, t: f64, arr: &mut Img<f32>) {
        // what is below both far edges is behind the floor of the ring
        let c = [
            screen(cam, [-AP, AP], 0.0),
            screen(cam, [-AP, -AP], 0.0),
            screen(cam, [AP, -AP], 0.0),
        ];
        let line = |a: P2, b: P2, x: f64| lerp(a.1, b.1, (x - a.0) / (b.0 - a.0));
        let edge = |x: f64| line(c[0], c[1], x).max(line(c[1], c[2], x));
        let mut order: Vec<usize> = (0..self.necks.len()).collect();
        let far = |i: usize| (self.necks[i].u - 0.5).abs() + 0.002 * self.necks[i].up;
        order.sort_by(|&a, &b| far(a).total_cmp(&far(b)));
        for i in order {
            let q = &self.necks[i];
            if t < q.t || t >= self.leaves(i) || t > self.stop + 0.4 {
                continue;
            }
            let (head, foot, s) = self.head(cam, foe, q, t);
            let (gaze, front, face) = self.eyes(cam, foe, q, head, t);
            let mut cv = Canvas::round((foot.0, foot.1 - 40.0), 46, 72);
            let root = (foot.0 + 9.0 * (dice(q.seed, 8) - 0.5), foot.1 + 16.0);
            neck_only(&mut cv, root, head, gaze, front, 0.86 * s, face);
            for y in cv.y0..cv.y0 + cv.h {
                for x in cv.x0..cv.x0 + cv.w {
                    let Some(col) = cv.get(x, y) else { continue };
                    let on = x >= 0 && y >= 0 && x < arr.w as i32 && y < arr.h as i32;
                    if on && f64::from(y) + 0.5 < edge(f64::from(x) + 0.5) {
                        for (v, k) in arr.px_mut(x as usize, y as usize).iter_mut().zip(col) {
                            *v = f32::from(k);
                        }
                    }
                }
            }
        }
    }

    /// Where it looks: its gaze, how far it is turned to us, its face.
    fn eyes(&self, cam: &Cam, foe: &Path, q: &Neck, head: P2, t: f64) -> (f64, f64, Face) {
        let r = |n: u64| dice(q.seed, 20 + n);
        let x = (t - self.t0) / self.beat;
        let a = (t - q.t) / self.beat;
        let to = self.target(cam, foe, t - q.slow);
        let d = sub(to, head);
        let mut at = dmath::atan2(-d.1, d.0);
        if at > PI / 2.0 {
            at -= TAU;
        }
        let near = 0.6 * (1.0 - (d.0.abs() / 60.0).min(1.0));
        // first it looks about: to one side, to the other
        let side = if r(0) < 0.5 { -0.05 } else { 0.05 - PI };
        let other = -PI - side;
        let turn = smooth(0.30, 0.42, a);
        let about = lerp(side, other, turn);
        let found = smooth(0.62, 0.74, a);
        let gaze = lerp(about, at, found);
        let turning = 4.0 * turn * (1.0 - turn);
        // (the first one reads the sign before it pushes it)
        let reads = if q.first {
            smooth(1.75, 1.9, x) * (1.0 - smooth(3.05, 3.2, x))
        } else {
            0.0
        };
        let gaze = lerp(gaze, -PI / 2.0, reads);
        let front = lerp(0.8 * turning, near, found);
        // nothing blinks once it is quiet
        let gapes = 0.9 + 1.3 * r(1);
        let v = ((t - q.t) / gapes + r(2)).rem_euclid(1.0) * gapes;
        let blink = if x < 4.3 && v < 0.12 {
            1.0 - (v / 0.06 - 1.0).abs()
        } else {
            0.0
        };
        let hot = smooth(4.4, 5.2, x);
        let face = Face {
            gape: 0.28 * hot * r(3) + 0.5 * smooth(5.7, 6.0, x),
            blink,
            brow: lerp(-0.25, 1.0, hot) * found,
        };
        (gaze, front, face)
    }

    /// The sign on the ropes.
    fn sign(&self, cam: &Cam, t: f64) -> Option<Prop> {
        let u = self.necks.first()?.u;
        let on = far_edge(u, A);
        let rope = screen(cam, on, 1.18);
        let s = 1.0;
        let a = t - self.seen;
        // it drops in, hangs, is knocked loose on one side, and off
        let mut c = (rope.0, rope.1 + 19.0);
        let down = 1.0 - smooth(0.0, 0.16, a);
        c.1 -= 150.0 * down;
        let mut rot = 0.10 * dmath::exp(-a * 5.0) * dmath::sin(a * 24.0);
        let side = if u < 0.5 { 1.0 } else { -1.0 };
        let hit = t - (self.t0 + 3.0 * self.beat);
        let hinge = (c.0 + side * 22.0, c.1 - 17.0);
        if hit > 0.0 {
            let swing = 1.0 - dmath::exp(-hit * 4.0) * dmath::cos(hit * 11.0);
            let by = side * 1.05 * swing;
            rot += by;
            c = add(hinge, turned(sub(c, hinge), by));
        }
        let off = t - self.stop.min(self.flood);
        if off > 0.0 {
            c = add(c, (side * -30.0 * off, 420.0 * off * off - 90.0 * off));
            rot -= side * 7.0 * off;
        }
        if off > 0.42 {
            return None;
        }
        let mut cv = Canvas::round(c, 48, 48);
        let cords = off <= 0.0;
        for x in [-22.0, 22.0] {
            let q = add(c, turned((x, -15.0), rot));
            if cords && (hit <= 0.0 || x * side > 0.0) && down <= 0.0 {
                let top = (rope.0 + x, rope.1 + x * if u < 0.5 { -0.62 } else { 0.62 });
                line(&mut cv, top, q, [214, 190, 150]);
            }
        }
        board(&mut cv, c, rot, s, self.n);
        Some(Prop {
            cv,
            z: depth(cam, on, 1.0),
            a: 1.0 - smooth(0.25, 0.42, off),
        })
    }

    /// Goose `g` at `t`: the middle of its body, which way it faces, its look, its size, its depth; and whether it is
    /// outside the near ropes.
    #[allow(clippy::type_complexity)]
    fn goose(&self, cam: &Cam, foe: &Path, g: &Goose, t: f64) -> Option<(P2, f64, f64, Small, f64, f64, bool)> {
        let gone = self.stop.min(g.t2);
        let away = 1.25 * self.beat + 0.1 * dice(g.seed, 1);
        if t < g.t0 || t > gone + away || g.t0 > self.stop {
            return None;
        }
        let r = |n: u64| dice(g.seed, n);
        let slot = |t: f64| {
            let (q, _) = foe.at(t);
            let k = scale(cam, q, R);
            // it boils
            let w = t * 9.0 + 6.0 * r(2);
            let j = (2.0 * dmath::sin(w), 1.6 * dmath::sin(1.7 * w));
            let at = add(screen(cam, q, R), mul(add(g.at.0, j), k));
            let z = depth(cam, q, R);
            let near = if g.at.1 {
                -0.03 - 0.012 * g.at.0.1.max(-20.0) - 0.3
            } else {
                0.05 - 0.01 * g.at.0.1
            };
            (at, z + near, k)
        };
        let facing = |v: P2| dmath::atan2(-1.5 * v.1, v.0);
        let inward = facing(mul(g.at.0, -1.0));
        let step = t * (3.4 + r(3)) + r(4);
        if t < g.t1 {
            // over the ropes
            let from = match g.from {
                Ok(n) => {
                    let (head, foot, _) = self.head(cam, foe, &self.necks[n], g.t0);
                    ((head.0 + foot.0) / 2.0, head.1 + 14.0)
                }
                Err(q) => q,
            };
            let (to, z, k) = slot(t);
            let u = (t - g.t0) / (g.t1 - g.t0);
            let v = u * (0.55 + 0.45 * u);
            let hop = (46.0 + 40.0 * r(5)) * 4.0 * v * (1.0 - v);
            let at = (lerp(from.0, to.0, v), lerp(from.1, to.1, v) - hop);
            let look = Small {
                wings: 1.0,
                peck: 0.0,
                gape: 1.0,
                over: 0.0,
                lift: 0.0,
            };
            let near = g.from.is_err() && u < 0.45;
            return Some((
                at,
                facing(sub(to, from)),
                step,
                look,
                g.s * k,
                z - 0.4 * (1.0 - u),
                near,
            ));
        }
        if t < gone {
            let (at, z, k) = slot(t);
            // it stabs all the time, and right down when the fight counts one there
            let own = dmath::sin(TAU * (t * (3.0 + 1.6 * r(6)) + r(7)));
            let mut peck = smooth(-0.2, 0.9, own);
            for &(t0, q) in &self.pecks {
                let a = t - t0;
                if (-0.05..0.12).contains(&a) {
                    let c = foe.at(t0).0;
                    let v = sub(screen(cam, q, R), screen(cam, c, R));
                    let (l, m) = (v.0 * g.at.0.0 + v.1 * g.at.0.1, len(v) * len(g.at.0));
                    if l > 0.75 * m {
                        peck = 1.0 - (a / 0.12).max(0.0);
                    }
                }
            }
            let flap = dmath::sin(t * (5.0 + 3.0 * r(8)) + 6.0 * r(9));
            let look = Small {
                wings: 0.45 + 0.4 * flap,
                peck,
                gape: 0.9 * (1.0 - peck),
                over: 0.0,
                lift: 3.0 * (1.0 - peck),
            };
            return Some((at, inward, step, look, g.s * k, z, false));
        }
        // off, every one its own way
        let (at, z, k) = slot(gone);
        let u = (t - gone) / away;
        let a = dmath::atan2(-g.at.0.1, g.at.0.0) + 0.7 * (r(10) - 0.5);
        // (more to the sides than up: the screen is narrow)
        let far = mul((dmath::cos(a) * 1.0, -dmath::sin(a) * 0.95), 400.0);
        let v = u * (0.35 + 0.65 * u);
        let hop = 38.0 * 4.0 * u * (1.0 - u) * (0.6 + 0.8 * r(11));
        let to = add(at, mul(far, v));
        let look = Small {
            wings: smooth(0.0, 0.12, u),
            peck: 0.0,
            gape: 1.0,
            over: 0.0,
            lift: 0.0,
        };
        let rim = screen(cam, [A, A], 0.0).1;
        let side = |x: f64| lerp(rim, screen(cam, [-A, A], 0.0).1, ((x - 180.0).abs() / 175.0).min(1.0));
        let out = far.1 > 0.0 && to.1 > side(to.0) - 26.0;
        Some((
            (to.0, to.1 - hop),
            facing(far),
            step * 1.2,
            look,
            g.s * k * (1.0 + 0.25 * u),
            z - 1.2 * u,
            out,
        ))
    }

    /// The gosling that comes back: where its feet are, which way it faces, its look, its depth, how much of it there is.
    fn small(&self, cam: &Cam, foe: &Path, t: f64) -> Option<(P2, f64, Chick, f64, f64, W2, f64)> {
        let (up, beat) = (self.last, self.beat);
        let run = self.scatter + 0.10 * beat;
        let sits = up + 1.05 * beat;
        let off = sits + 1.15 * beat;
        if self.stop < off || t < run || t > off {
            return None;
        }
        let top = |t: f64| {
            let (q, h) = foe.at(t);
            (add(screen(cam, q, R + h), (0.0, -25.0 * scale(cam, q, R))), q)
        };
        let step = t * 7.0;
        let leap = up - 0.42 * beat;
        let look = |mood: Mood, walks: bool, heart: f64| Chick {
            step,
            walks,
            mood,
            heart,
        };
        let yaw = |a: P2, b: P2| dmath::atan2(-(b.1 - a.1), b.0 - a.0);
        if t < leap {
            let u = (t - run) / (leap - run);
            let foot = plus(foe.at(leap).0, unit(sub2(self.way.0, foe.at(leap).0)), 0.95);
            let q = mid(self.way.0, foot, u);
            let at = screen(cam, q, 0.0);
            let to = screen(cam, foe.at(t).0, 0.0);
            return Some((
                at,
                yaw(at, to),
                look(Mood::Run, true, 0.0),
                depth(cam, q, R),
                smooth(0.0, 0.12, u),
                q,
                0.0,
            ));
        }
        if t < sits {
            let (at, q) = top(t);
            let z = depth(cam, q, R) - 0.35;
            if t < up {
                // up onto its head
                let u = (t - leap) / (up - leap);
                let foot = plus(foe.at(leap).0, unit(sub2(self.way.0, foe.at(leap).0)), 0.95);
                let from = screen(cam, foot, 0.0);
                let c = (
                    lerp(from.0, at.0, u),
                    lerp(from.1, at.1, u) - 34.0 * 4.0 * u * (1.0 - u),
                );
                return Some((
                    c,
                    yaw(from, at),
                    look(Mood::Peep, true, 0.0),
                    z,
                    1.0,
                    mid(foot, q, u),
                    0.6,
                ));
            }
            // it has it. It looks at us
            let a = (t - up) / beat;
            let love = smooth(0.42, 0.5, a);
            let mood = if love > 0.0 { Mood::Love } else { Mood::Sit };
            let side = yaw((0.0, 0.0), sub(screen(cam, self.way.1, 0.0), at));
            let yaw = if a < 0.18 { side } else { -PI / 2.0 };
            let c = add(at, (0.0, -4.0 * 4.0 * love * (1.0 - love)));
            return Some((c, yaw, look(mood, false, love), z, 1.0, q, 1.2));
        }
        let u = (t - sits) / (off - sits);
        let (from, q) = top(sits);
        let land = 0.22;
        let foot = mid(q, self.way.1, land * 1.2);
        let to = screen(cam, foot, 0.0);
        if u < land {
            let v = u / land;
            let c = (
                lerp(from.0, to.0, v),
                lerp(from.1, to.1, v) - 16.0 * 4.0 * v * (1.0 - v),
            );
            return Some((
                c,
                yaw(from, to),
                look(Mood::Peep, true, 0.0),
                depth(cam, q, R) - 0.35,
                1.0,
                foot,
                0.4,
            ));
        }
        let q = mid(foot, self.way.1, (u - land) / (1.0 - land));
        let at = screen(cam, q, 0.0);
        let end = screen(cam, self.way.1, 0.0);
        let a = 1.0 - smooth(0.88, 1.0, u);
        Some((
            at,
            yaw(to, end),
            look(Mood::Run, true, 0.0),
            depth(cam, q, R),
            a,
            q,
            0.0,
        ))
    }
}

fn len(a: P2) -> f64 {
    (a.0 * a.0 + a.1 * a.1).sqrt()
}

fn sub2(a: W2, b: W2) -> W2 {
    [a[0] - b[0], a[1] - b[1]]
}

fn unit(a: W2) -> W2 {
    let l = gap(a, [0.0; 2]).max(1e-6);
    [a[0] / l, a[1] / l]
}

/// A thin cord.
fn line(cv: &mut Canvas, a: P2, b: P2, col: Rgb) {
    let n = (len(sub(b, a)) * 1.5).ceil().max(1.0) as i32;
    for i in 0..=n {
        let u = f64::from(i) / f64::from(n);
        cv.put(lerp(a.0, b.0, u).floor() as i32, lerp(a.1, b.1, u).floor() as i32, col);
    }
}

/// The sign, its middle at `c`, turned by `rot`. Something has been eating it since the last time: the second one lacks
/// a corner, the third one two.
fn board(cv: &mut Canvas, c: P2, rot: f64, s: f64, n: usize) {
    const TEXT: [&str; 3] = ["DO NOT", "FEED THE", "GEESE"];
    let (w, h) = (28.0, 17.0);
    // the bites out of the lower right and the lower left corner
    let bites = [[0.0, 0.0], [12.0, 0.0], [13.0, 11.0]][n.min(2)];
    let q = |x: f64, y: f64| add(c, mul(turned((x, y), rot), s));
    let rect = |m: f64| {
        let corner = |side: f64, bite: f64| {
            let r = bite - m;
            // where the bite's edge meets the two sides
            let a = dmath::atan2(m, (r * r - m * m).max(0.0).sqrt());
            let n = if bite > 0.0 { 6 } else { 0 };
            (0..=n).map(move |i| {
                if n == 0 {
                    return (side * (w + m), h + m);
                }
                let v = lerp(PI / 2.0 - a, PI + a, f64::from(i) / f64::from(n));
                (side * (w + r * dmath::cos(v)), h - r * dmath::sin(v))
            })
        };
        let mut p = vec![(-w - m, -h - m), (w + m, -h - m)];
        p.extend(corner(1.0, bites[0]));
        p.extend(corner(-1.0, bites[1]).rev());
        p.into_iter().map(|(x, y)| q(x, y)).collect::<Vec<P2>>()
    };
    flat(cv, &rect(0.0), [196, 36, 40], Some(OUT));
    flat(cv, &rect(-2.0), [255, 250, 232], None);
    // the dots of the font, looked up pixel by pixel, so that it can hang askew
    let mut on = std::collections::HashSet::new();
    for (j, row) in TEXT.iter().enumerate() {
        let wide = 6 * row.chars().count() as i32 - 1;
        for (i, ch) in row.chars().enumerate() {
            let Some(g) = font::glyph(ch) else { continue };
            for (y, line) in g.iter().enumerate() {
                for (x, dot) in line.iter().enumerate() {
                    if *dot {
                        on.insert((6 * i as i32 + x as i32 - wide / 2, y as i32 + 9 * j as i32 - 13, j));
                    }
                }
            }
        }
    }
    let m = 34;
    let (x0, y0) = (c.0.floor() as i32, c.1.floor() as i32);
    for y in y0 - m..=y0 + m {
        for x in x0 - m..=x0 + m {
            let v = turned((f64::from(x - x0), f64::from(y - y0)), -rot);
            let (u, w) = ((v.0 / s).round() as i32, (v.1 / s).round() as i32);
            for j in 0..TEXT.len() {
                if on.contains(&(u, w, j)) {
                    cv.put(x, y, if j == 0 { [206, 24, 36] } else { [44, 32, 48] });
                }
            }
        }
    }
}

/// A crumb.
fn crumb(cv: &mut Canvas, c: P2, r: f64) {
    cv.disc(c, r + 1.0, OUT);
    cv.disc(c, r, CRUMB[1]);
    cv.disc((c.0 - 0.4, c.1 - 0.5), r * 0.72, CRUMB[0]);
}

impl Feed {
    /// Reads them from the fight's events and the goose's performance; `k` is the goose's side.
    pub fn read(p: &PictureCtx, k: usize, track: &Track) -> Feed {
        let beat = p.show.grid.beat;
        let mut feed = Feed { k, ..Feed::default() };
        let thrown: Vec<_> = mine(p, k, "tn_bread").filter(|e| e.f(7) < p.t_ko).collect();
        if thrown.is_empty() {
            return feed;
        }
        feed.foe = Path::new(p, 1 - k);
        for (n, e) in thrown.iter().enumerate() {
            let (seen, t0, lands) = (e.t, e.f(7), e.f(5));
            let until = thrown.get(n + 1).map_or(f64::INFINITY, |q| q.t);
            let of = |kind: &'static str| {
                mine(p, k, kind)
                    .find(|q| q.t >= seen && q.t < until && q.t <= p.t_ko + 1e-6)
                    .map(|q| q.t)
            };
            let plan = |x: f64| t0 + x * beat;
            let last = of("tn_last");
            // (its end, if nothing cuts it short)
            let ends = last.unwrap_or(plan(9.0)) + 2.3 * beat;
            let stop = if p.t_ko < ends { p.t_hs + 0.02 } else { f64::INFINITY };
            let more = usize::from(n > 0);
            // the sign hangs on the side where the captions are not
            let hangs = if k == 0 { 0.74 } else { 0.26 };
            let beak = track.at(t0).map_or((56.0, -50.0), |m| {
                let mut pose = m.pose.clone();
                (pose.c, pose.s) = ((0.0, 0.0), 1.0);
                pose.beak().0
            });
            let mut q = Loaf {
                n,
                beak,
                thing: if e.i(6) == 0 { Thing::Bread } else { Thing::Baguette },
                beat,
                seen,
                t0,
                lands,
                from: [e.f(3), e.f(4)],
                crumb: of("tn_crumb").unwrap_or(plan(5.5)),
                flood: of("tn_flood").unwrap_or(plan(6.0)),
                scatter: of("tn_scatter").unwrap_or(plan(8.0)),
                last: last.unwrap_or(plan(9.0)),
                stop,
                pecks: mine(p, k, "tn_peck")
                    .filter(|q| q.t >= seen && q.t < until)
                    .map(|q| (q.t, [q.f(4), q.f(5)]))
                    .collect(),
                necks: necks(NECKS[more], t0, beat, hangs, 40 + n as u64),
                geese: Vec::new(),
                way: ([0.0; 2], [0.0; 2]),
            };
            q.geese = feed.flock(&q);
            // in at the nearest ropes, out at the next ones
            let at = feed.foe.at(q.last).0;
            let ends = [[A, at[1]], [-A, at[1]], [at[0], A], [at[0], -A]];
            let mut near = ends;
            near.sort_by(|a, b| gap(*a, at).total_cmp(&gap(*b, at)));
            q.way = (near[0], near[1]);
            for (i, &(t, at)) in q.pecks.iter().enumerate() {
                feed.fluffs.push(Fluff {
                    t,
                    at,
                    h: R + 0.2,
                    n: 2 + more as u64,
                    wide: 1.3,
                    seed: 6000 + 100 * n as u64 + i as u64,
                });
            }
            if q.flood < p.t_ko {
                let t = q.cut(q.scatter);
                feed.fluffs.push(Fluff {
                    t,
                    at: feed.foe.at(t).0,
                    h: R + 0.3,
                    n: 14 + 6 * more as u64,
                    wide: 2.0,
                    seed: 6900 + n as u64,
                });
            }
            feed.loaves.push(q);
        }
        feed
    }

    /// The geese of a loaf: those behind the far ropes, and as many again from outside the near ones.
    fn flock(&self, q: &Loaf) -> Vec<Goose> {
        let beat = q.beat;
        let near = NEAR + 2 * usize::from(q.n > 0);
        // from every side in turn
        let mut from: Vec<Result<usize, P2>> = Vec::new();
        let places = [
            (-24.0, 330.0),
            (384.0, 336.0),
            (60.0, 470.0),
            (300.0, 474.0),
            (-28.0, 392.0),
            (388.0, 398.0),
            (150.0, 500.0),
            (210.0, 500.0),
        ];
        let (mut i, mut j) = (0, 0);
        while i < q.necks.len() || j < near {
            if i < q.necks.len() {
                from.push(Ok(i));
                i += 1;
            }
            if j < near && (i % 2 == 0 || i >= q.necks.len()) {
                from.push(Err(places[j % places.len()]));
                j += 1;
            }
        }
        let n = from.len();
        let room = if q.n > 0 { HEAP.len() } else { HEAP.len() - 4 };
        let mut out = Vec::new();
        for (i, from) in from.into_iter().enumerate() {
            let seed = 9000 + 100 * q.n as u64 + i as u64;
            let r = |j: u64| dice(seed, 40 + j);
            let wide = i as f64 / n as f64;
            let t0 = q.flood - 0.16 * beat + (0.10 * wide + 0.12 * r(0)) * beat;
            let t1 = q.flood + (0.18 + 0.62 * wide) * beat;
            // those that find no room crowd round the outside
            let at = if i < room {
                let h = HEAP[i];
                ((h.0, h.1), h.2)
            } else {
                let a = TAU * (0.07 + 0.618 * i as f64);
                let v = (72.0 * dmath::cos(a), 10.0 - 44.0 * dmath::sin(a));
                (v, v.1 > 0.0)
            };
            out.push(Goose {
                from,
                t0,
                t1,
                t2: q.scatter + 0.10 * r(1),
                at,
                seed,
                s: 0.80 + 0.14 * r(2),
            });
        }
        out
    }

    /// What lies flat on the floor: shadows, prints; and the necks behind the far ropes.
    pub fn floor(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let (cam, t) = (f.cam, clock(p, f.t));
        for q in self.loaves.iter().filter(|q| q.on(t)) {
            q.draw_necks(cam, &self.foe, t, arr);
            let there = q.geese.iter().filter(|g| t >= g.t1 && t < g.t2.min(q.stop)).count();
            if there > 0 {
                let r = 0.7 + 0.5 * (there as f64 / 12.0).min(1.0);
                shade(p, cam, self.foe.at(t).0, r, 0.36, [226, 226, 255], arr);
            }
            if let Some((.., a, at, up)) = q.small(cam, &self.foe, t) {
                shade(p, cam, at, 0.22 / (1.0 + up), 0.36 * a, [255, 206, 70], arr);
            }
        }
    }

    /// What stands among the balls.
    pub fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<Prop> {
        let (cam, t) = (f.cam, clock(p, f.t));
        let mut out = Vec::new();
        let foe = &f.fs[1 - self.k];
        for q in self.loaves.iter().filter(|q| q.on(t)) {
            out.extend(q.sign(cam, t));
            out.extend(self.riding(cam, f, q, t));
            if foe.vis && !foe.shattered {
                self.loaf(cam, q, t, &mut out);
            }
            for g in &q.geese {
                if let Some((at, yaw, step, look, s, z, false)) = q.goose(cam, &self.foe, g, t) {
                    out.push(Prop::new(bird(at, yaw, step, look, s), z));
                }
            }
            out.extend(self.child(cam, q, t));
        }
        for q in &self.fluffs {
            q.items(cam, f.t, &mut out);
        }
        out
    }

    /// What rides on the enemy's head: before its HP ring.
    pub fn before_rings(&self, p: &PictureCtx, f: &FrameCtx<'_>, depth: &Img<f32>) -> Vec<usize> {
        let (cam, t) = (f.cam, clock(p, f.t));
        let mut some = Vec::new();
        for q in self.loaves.iter().filter(|q| q.on(t)) {
            some.extend(self.riding(cam, f, q, t));
            some.extend(self.child(cam, q, t));
        }
        some.iter().flat_map(|q| q.shown(depth)).collect()
    }

    /// The gosling that comes back.
    fn child(&self, cam: &Cam, q: &Loaf, t: f64) -> Option<Prop> {
        let (at, yaw, look, z, a, ..) = q.small(cam, &self.foe, t)?;
        let mut cv = Canvas::round(add(at, (0.0, -14.0)), 32, 36);
        gosling(&mut cv, at, yaw, look, KID);
        if t >= q.last && t < q.last + 1.3 * q.beat && dmath::cos(yaw).abs() < 0.5 {
            // it has it in its beak
            crumb(&mut cv, add(at, (0.0, -7.5 * KID)), 2.2);
        }
        Some(Prop { cv, z, a })
    }

    /// The bread, on its way and on the enemy's head.
    fn riding(&self, cam: &Cam, f: &FrameCtx<'_>, q: &Loaf, t: f64) -> Option<Prop> {
        let foe = &f.fs[1 - self.k];
        let eaten = q.pecks.iter().filter(|x| t >= x.0).count();
        if !foe.vis || foe.shattered || t < q.t0 || t >= q.stop || eaten >= WHOLE {
            return None;
        }
        let (c, _) = self.foe.at(t);
        let (s, z) = (scale(cam, c, R), depth(cam, c, R) - 0.06);
        let (at, tilt, squash) = q.bread(cam, &self.foe, t);
        let k = s * (1.0 - 0.05 * eaten as f64);
        let half = if q.thing == Thing::Bread { 11.0 } else { 30.0 };
        let mut cv = Canvas::round(at, 60, 50);
        // (wide when it has just landed)
        let long = if t < q.lands { 1.0 } else { squash };
        q.thing
            .draw(&mut cv, sub(at, mul(dir(tilt), half * k * long)), tilt, k, long);
        let z = if t < q.lands {
            z.min(depth(cam, q.from, R)) - 0.3
        } else {
            z
        };
        Some(Prop::new(cv, z))
    }

    /// What falls off the bread, and what is left of it.
    fn loaf(&self, cam: &Cam, q: &Loaf, t: f64, out: &mut Vec<Prop>) {
        let foe = &self.foe;
        let (c, _) = foe.at(t);
        let (s, z) = (scale(cam, c, R), depth(cam, c, R) - 0.06);
        // it breaks up under their beaks
        if let Some(&(t1, _)) = q.pecks.get(WHOLE - 1)
            && (0.0..0.7).contains(&(t - t1))
        {
            let (at, tilt, _) = q.bread(cam, foe, t1);
            let mut cv = Canvas::round(at, 110, 90);
            chips(
                &mut cv,
                &q.thing,
                sub(at, mul(dir(tilt), 11.0)),
                tilt,
                s,
                (0.0, -14.0),
                (t - t1) / 0.7,
                77,
            );
            out.push(Prop::new(cv, z - 0.8));
        }
        let mut bits = |t0: f64, at: P2, n: u64, seed: u64, wide: f64| {
            let a = t - t0;
            if !(0.0..0.5).contains(&a) {
                return;
            }
            let mut cv = Canvas::round(at, 70, 80);
            for i in 0..n {
                let r = |j: u64| dice(seed, 5 * i + j);
                let v = (wide * 2.0 * (r(0) - 0.5), -60.0 - 90.0 * r(1));
                let c = add(at, (v.0 * a, v.1 * a + 300.0 * a * a));
                crumb(&mut cv, c, (0.9 + 0.9 * r(2)) * (1.0 - a));
            }
            out.push(Prop::new(cv, z - 0.7));
        };
        bits(q.lands, q.bread(cam, foe, q.lands).0, 6, 11, 80.0);
        for (i, &(t0, at)) in q.pecks.iter().enumerate() {
            bits(t0, screen(cam, at, R + 0.3), 3, 100 + i as u64, 110.0);
        }
        // THE crumb
        if t >= q.crumb && t < q.flood && t < q.stop {
            let mut cv = Canvas::round(q.falling(cam, foe, t), 8, 8);
            crumb(&mut cv, q.falling(cam, foe, t), 2.4);
            out.push(Prop::new(cv, z - 0.4));
        }
        // the last one is left lying on its head
        if t >= q.scatter && t < q.last && t < q.stop {
            let at = add(screen(cam, c, R + foe.at(t).1), (0.0, -26.0 * s));
            let mut cv = Canvas::round(at, 12, 12);
            crumb(&mut cv, at, 2.4);
            // it shines
            let w = ((t - q.scatter) / q.beat * 2.0).fract();
            let l = 5.0 * (1.0 - (2.0 * w - 1.0).abs());
            for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                line(
                    &mut cv,
                    add(at, (4.0 * x, 4.0 * y - 1.0)),
                    add(at, ((4.0 + l) * x, (4.0 + l) * y - 1.0)),
                    [255, 252, 220],
                );
            }
            out.push(Prop::new(cv, z - 0.4));
        }
    }

    /// What goes over everything in the ring: the geese in front of the ropes.
    pub fn over(&self, p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        let (cam, t) = (f.cam, clock(p, f.t));
        for q in self.loaves.iter().filter(|q| q.on(t)) {
            for g in &q.geese {
                if let Some((at, yaw, step, look, s, _, true)) = q.goose(cam, &self.foe, g, t) {
                    bird(at, yaw, step, look, s).lay_over(arr, 1.0);
                }
            }
        }
    }
}

/// A goose of the flock on its own canvas.
fn bird(at: P2, yaw: f64, step: f64, look: Small, s: f64) -> Canvas {
    let mut cv = Canvas::round((at.0, at.1 - 8.0), 46, 46);
    goose_small(&mut cv, at, yaw, step, s, look);
    cv
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A place in the heap is nobody else's, and none is on the middle of the ball, where its HP is.
    #[test]
    fn the_heap_leaves_the_ball_free() {
        for (i, a) in HEAP.iter().enumerate() {
            assert!(len((a.0, a.1)) > 28.0, "{a:?}");
            for b in &HEAP[..i] {
                assert!(len((a.0 - b.0, a.1 - b.1)) > 12.0, "{a:?} {b:?}");
            }
        }
    }

    /// The necks are up in time, never two at one place, and none at the corner post.
    #[test]
    fn the_necks_are_no_fence() {
        for (n, all) in NECKS.iter().enumerate() {
            let q = necks(*all, 10.0, 0.5, 0.74, 40 + n as u64);
            assert_eq!(q.len(), all[3]);
            assert!((q[0].u - 0.74).abs() < 0.05, "the first is behind the sign");
            for (b, &m) in all.iter().enumerate() {
                let up = q.iter().filter(|q| q.t < 10.0 + 0.5 * (b as f64 + 1.35)).count();
                assert_eq!(up, m, "beat {b}");
            }
            let mut u: Vec<f64> = q.iter().map(|q| q.u).collect();
            u.sort_by(f64::total_cmp);
            let gaps: Vec<f64> = u.windows(2).map(|w| w[1] - w[0]).collect();
            assert!(gaps.iter().all(|&g| g > 0.008), "{gaps:?}");
            assert!(u.iter().all(|&u| (u - 0.5).abs() > 0.015), "{u:?}");
        }
    }
}
