//! TAKE A NUMBER (`bf_sim::brain::contralto::stamp`) in the picture. A paper ticket, No. 2, slaps onto the enemy. A
//! wooden rubber stamp bigger than a ball hangs over it, its square shadow and four red corners following it on the
//! floor; the label on its block says what it will print. The corners snap shut, and down it comes: No. 1, No. 3, and
//! from twice the height DENIED. Whoever is under it is hammered flat and pops up with DENIED across its glass. Wet red
//! blots fly from every stamp, and the ball prints DENIED on the floor as it rolls away, paler each time. Its next
//! attack drops out of it as a crumpled paper ball.
//!
//! The hovering stamp follows the enemy as it is drawn; from `cs_lock` on it stands where the engine will strike.

use std::sync::OnceLock;

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::Cam;
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, to_world};

use super::draw::{
    INK, P2, PAPER, PAPER_LIGHT, PAPER_SHADE, STAMP, Sheet, W2, WHITE, dirv, dust_ring, edge, fill, lerp, lerp_p,
    lerp2, line, mix, oval, px, rnd, ss, star,
};

// ------------------------------------------------------------------ the engine's numbers (keep in step)

/// Beats from the start to each blow and to the end; the beats each leaves the enemy flat.
const AT: [f64; 3] = [2.0, 4.0, 6.0];
const END: f64 = 8.0;
const FLAT: [f64; 3] = [0.75, 0.75, 1.0];

// ------------------------------------------------------------------ the picture's

/// The way across the picture and the way towards the camera, on the floor.
const U: W2 = [std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2];
const D: W2 = [std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2];
/// The block: half its width, half its depth, its height, its rubber's.
const HALF_U: f64 = 1.2;
const HALF_D: f64 = 0.88;
const BLOCK: f64 = 1.15;
const SOLE: f64 = 0.24;
/// How high it hangs before each blow, and where it comes from.
const HANG: [f64; 3] = [4.2, 4.2, 5.6];
const AWAY: f64 = 13.0;
/// Beats: it comes in; it stays down after a blow; it is up again.
const COME: f64 = 0.6;
const DOWN: [f64; 3] = [0.22, 0.22, 0.4];
const UP: f64 = 0.6;
/// Seconds it falls.
const FALL: f64 = 0.1;
/// Seconds a print stays on the floor, and it fades.
const PRINT: f64 = 3.6;
const FADE: f64 = 0.9;
const LABELS: [&str; 3] = ["No. 1", "No. 3", "DENIED"];

const WOOD: [bf_picture::camera::V3; 4] = [
    [244.0, 196.0, 138.0],
    [212.0, 152.0, 96.0],
    [160.0, 100.0, 62.0],
    [104.0, 60.0, 44.0],
];

/// One TAKE A NUMBER.
#[derive(Clone, Debug)]
pub(super) struct Run {
    t0: f64,
    beat: f64,
    lock: [Option<(f64, W2)>; 3],
    blow: [Option<(f64, W2, bool)>; 3],
    refuse: Option<(f64, W2)>,
    end: Option<f64>,
    /// When the K.O. stopped it, if it did.
    ko: Option<f64>,
    /// The prints the wet ball leaves as it rolls: when, where, which way (on the floor), how strong.
    rolls: Vec<(f64, W2, W2, f64)>,
}

/// Reads one event of the fighter's.
pub(super) fn read(runs: &mut Vec<Run>, e: &Event) {
    if e.kind == "cs_start" {
        runs.push(Run {
            t0: e.f(3),
            beat: e.f(4).max(0.1),
            lock: [None; 3],
            blow: [None; 3],
            refuse: None,
            end: None,
            ko: None,
            rolls: Vec::new(),
        });
        return;
    }
    let Some(r) = runs.last_mut().filter(|r| r.end.is_none()) else {
        return;
    };
    let i = || e.i(3).clamp(0, 2) as usize;
    match e.kind.as_str() {
        "cs_lock" => r.lock[i()] = Some((e.t, [e.f(4), e.f(5)])),
        "cs_stamp" => r.blow[i()] = Some((e.t, [e.f(4), e.f(5)], e.i(6) != 0)),
        "cs_refuse" => r.refuse = Some((e.t, [e.f(3), e.f(4)])),
        "cs_end" => r.end = Some(e.t),
        _ => {}
    }
}

/// Once all events are read: where the wet ball prints as it rolls away.
pub(super) fn finish(runs: &mut [Run], p: &PictureCtx, k: usize) {
    if let Some(r) = runs.last_mut().filter(|r| r.end.is_none_or(|e| e >= p.t_ko)) {
        (r.end, r.ko) = (None, Some(p.t_ko));
    }
    for r in runs {
        let Some((tb, _, true)) = r.blow[2] else { continue };
        let t0 = tb + FLAT[2] * r.beat;
        let at = |t: f64| p.run.p(p.sim_i(t), 1 - k);
        let mut last = at(t0);
        let mut n = 0;
        for i in 1..100 {
            let t = t0 + f64::from(i) / 30.0;
            if t >= p.t_ko || n == 3 {
                break;
            }
            let q = at(t);
            let d = [q[0] - last[0], q[1] - last[1]];
            let far = dmath::hypot(d[0], d[1]);
            if far >= 1.35 {
                r.rolls.push((t, q, [d[0] / far, d[1] / far], [0.95, 0.68, 0.42][n]));
                last = q;
                n += 1;
            }
        }
    }
}

/// Where the stamp is: over which spot, how high its rubber is, which label it shows and how far that is turned (0 flat
/// on), and whether it has stopped following.
#[derive(Clone, Copy, Debug)]
struct Pose {
    c: W2,
    h: f64,
    label: usize,
    turn: f64,
    locked: bool,
}

impl Run {
    fn tb(&self, b: f64) -> f64 {
        self.t0 + b * self.beat
    }

    /// Whether it was cut short.
    fn cut(&self, t: f64) -> bool {
        self.end.is_some_and(|te| t >= te && te < self.tb(END) - 0.02)
    }

    /// The stamp at `t`, with the enemy at `foe`: once the K.O. has stopped it, it goes up and away.
    fn pose(&self, t: f64, foe: W2) -> Option<Pose> {
        let Some(ko) = self.ko.filter(|&k| t >= k) else {
            return self.pose_in(t, foe);
        };
        let q = ((t - ko - 0.1) / 0.4).max(0.0);
        let mut p = self.pose_in(ko - 1e-3, foe).filter(|_| q < 1.0)?;
        p.h += AWAY * q * q;
        Some(p)
    }

    /// The stamp at `t` while the fight runs.
    fn pose_in(&self, t: f64, foe: W2) -> Option<Pose> {
        let b = (t - self.t0) / self.beat;
        if b < 0.0 || self.cut(t) {
            return None;
        }
        // the last blow struck, and the next
        let done = AT.iter().filter(|&&a| b >= a).count();
        if done > 0 {
            let i = done - 1;
            let (tb, c, _) = self.blow[i]?;
            let a = (t - tb) / self.beat;
            if a < DOWN[i] {
                return Some(Pose {
                    c,
                    h: 0.0,
                    label: i,
                    turn: 0.0,
                    locked: true,
                });
            }
            if i == 2 {
                // up and away
                let q = (a - DOWN[2]) / 1.0;
                return (q < 1.0).then_some(Pose {
                    c,
                    h: AWAY * q * q,
                    label: 2,
                    turn: 0.0,
                    locked: true,
                });
            }
            let q = ss(DOWN[i], DOWN[i] + UP, a);
            if q < 1.0 {
                // back up over the enemy, its label turning to the next
                return Some(Pose {
                    c: lerp2(c, foe, q),
                    h: HANG[i + 1] * q,
                    label: if q < 0.5 { i } else { i + 1 },
                    turn: 1.0 - (2.0 * q - 1.0).abs(),
                    locked: false,
                });
            }
        }
        let i = done.min(2);
        let tb = self.tb(AT[i]);
        let mut p = Pose {
            c: foe,
            h: HANG[i] + 0.12 * dmath::sin(TAU * b * 0.5),
            label: i,
            turn: 0.0,
            locked: false,
        };
        if b < COME {
            let q = b / COME;
            p.h = lerp(AWAY, HANG[0], 1.0 - (1.0 - q) * (1.0 - q));
        }
        if let Some((tl, c)) = self.lock[i].filter(|l| t >= l.0) {
            p.c = lerp2(foe, c, ss(0.0, 0.07, t - tl));
            p.locked = true;
            // up a little, then down
            let left = tb - t;
            if left > FALL {
                p.h += 0.5 * ss(0.0, 1.0, (t - tl) / (tb - FALL - tl).max(0.02));
            } else {
                let q = 1.0 - left / FALL;
                p.h = (HANG[i] + 0.5) * (1.0 - q * q);
            }
        }
        Some(p)
    }

    /// Whether the block hides the enemy at `t`; else, when it lies flat, since how many seconds and for how many.
    fn under(&self, t: f64) -> Option<(usize, f64, f64)> {
        let i = AT.iter().rposition(|&a| t >= self.tb(a))?;
        let (tb, _, hit) = self.blow[i]?;
        let a = t - tb;
        (hit && a >= 0.0 && a < (FLAT[i] + 0.35) * self.beat).then_some((i, a, FLAT[i] * self.beat))
    }
}

/// The run under way at `t`, or the last.
fn at_t(runs: &[Run], t: f64) -> Option<&Run> {
    runs.iter().rev().find(|r| r.t0 <= t)
}

/// What the stamp does to the enemy at `t`.
#[derive(Clone, Copy, Debug)]
pub(super) enum Under {
    /// The block is on it: it is not seen.
    Hidden,
    /// Flat, or popping up again: its width and height.
    Flat(f64, f64, bool),
}

pub(super) fn foe(runs: &[Run], t: f64) -> Option<Under> {
    let r = at_t(runs, t)?;
    if r.cut(t) {
        return None;
    }
    let (i, a, flat) = r.under(t)?;
    if a < DOWN[i] * r.beat + 0.03 {
        return Some(Under::Hidden);
    }
    if a < flat {
        // it lies there and quivers once
        let q = (a - DOWN[i] * r.beat) / 0.12;
        let w = 0.06 * (1.0 - q).max(0.0) * dmath::sin(q * 9.0);
        return Some(Under::Flat(1.62 + w, 0.36 - 0.5 * w, true));
    }
    // it pops up, too tall, and settles
    let q = ((a - flat) / (0.35 * r.beat)).clamp(0.0, 1.0);
    let k = (1.0 - q) * dmath::cos(q * 2.2 * PI);
    Some(Under::Flat(1.0 - 0.3 * k, 1.0 + 0.42 * k, false))
}

/// Whether the block hides a ball at `q` (the enemy is at `foe`): its health ring and its number would lie on the wood.
pub(super) fn hides(runs: &[Run], t: f64, q: W2, foe: W2) -> bool {
    let Some(p) = at_t(runs, t).and_then(|r| r.pose(t, foe)) else {
        return false;
    };
    let d = [q[0] - p.c[0], q[1] - p.c[1]];
    let (across, near) = (d[0] * U[0] + d[1] * U[1], d[0] * D[0] + d[1] * D[1]);
    // on the picture, in units of a ball's width across: 0.85 up a step into it, 0.5 up a step of height
    let up = 0.5 * (p.h - R) - 0.85 * -near;
    let half = 0.85 * HALF_D;
    across.abs() < HALF_U + 0.45 && near < HALF_D && up < half + 0.2 && up > -half - 0.5 * (SOLE + BLOCK) - 0.75
}

// ------------------------------------------------------------------ paper and ink

/// The three prints.
fn prints() -> &'static [Sheet; 3] {
    static S: OnceLock<[Sheet; 3]> = OnceLock::new();
    S.get_or_init(|| {
        std::array::from_fn(|i| {
            let mut s = Sheet::new(88, 34, STAMP, 0.0);
            s.frame(0, 0, 88, 34, 3, STAMP, 0.92);
            s.frame(5, 5, 83, 29, 1, STAMP, 0.92);
            s.text_mid(LABELS[i], 10, 2, STAMP, 0.95);
            s.wear(i as u64 + 3, 0.13);
            s
        })
    })
}

/// The labels on the block's front.
fn plates() -> &'static [Sheet; 3] {
    static S: OnceLock<[Sheet; 3]> = OnceLock::new();
    S.get_or_init(|| {
        std::array::from_fn(|i| {
            let mut s = Sheet::new(84, 22, PAPER_LIGHT, 1.0);
            s.frame(0, 0, 84, 22, 1, INK, 1.0);
            s.rect(1, 19, 83, 21, PAPER, 1.0);
            s.text_mid(LABELS[i], 4, 2, STAMP, 1.0);
            s
        })
    })
}

/// DENIED as it stays on the glass.
fn on_glass() -> &'static Sheet {
    static S: OnceLock<Sheet> = OnceLock::new();
    S.get_or_init(|| {
        let mut s = Sheet::new(45, 15, PAPER_LIGHT, 0.0);
        s.rect(1, 1, 44, 14, PAPER_LIGHT, 0.9);
        s.frame(0, 0, 45, 15, 2, STAMP, 1.0);
        s.text_mid("DENIED", 4, 1, STAMP, 1.0);
        s
    })
}

/// The ticket.
fn ticket() -> &'static Sheet {
    static S: OnceLock<Sheet> = OnceLock::new();
    S.get_or_init(|| {
        let mut s = Sheet::new(32, 17, PAPER_LIGHT, 1.0);
        s.frame(0, 0, 32, 17, 1, INK, 1.0);
        s.rect(1, 14, 31, 16, PAPER, 1.0);
        // its torn edge
        for x in (2..31).step_by(3) {
            s.set(x, 0, INK, 0.0);
            s.set(x, 1, INK, 1.0);
        }
        s.text_mid("No.2", 5, 1, INK, 1.0);
        s
    })
}

/// A sheet on the floor: its middle, the way its text runs, half its width and half its height in units.
fn floor_print(arr: &mut Img<f32>, cam: &Cam, s: &Sheet, c: W2, way: W2, half: W2, a: f64) {
    let down = [-way[1], way[0]];
    let q = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(u, v)| {
        px(
            cam,
            [
                c[0] + way[0] * half[0] * u + down[0] * half[1] * v,
                c[1] + way[1] * half[0] * u + down[1] * half[1] * v,
            ],
            0.01,
        )
    });
    s.lay(arr, q, a);
}

/// The way across the picture, turned by `a`.
fn tilted(a: f64) -> W2 {
    let g = dirv(-PI / 4.0 + a);
    [g[0], g[1]]
}

// ------------------------------------------------------------------ drawing

/// What lies on the floor: the prints, the blots, the shadow and the four corners round where it will strike.
pub(super) fn floor(runs: &[Run], arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize) {
    let t = f.t;
    let Some(r) = at_t(runs, t) else { return };
    let cam = f.cam;
    let fade = |t0: f64, life: f64| 1.0 - ss(life - FADE, life, t - t0);
    for (i, &b) in r.blow.iter().enumerate() {
        let Some((tb, c, _)) = b.filter(|b| t >= b.0) else {
            continue;
        };
        // the next number is stamped over the last
        let next = r.blow.get(i + 1).copied().flatten().map_or(f64::MAX, |n| n.0);
        let a = fade(tb, PRINT) * (1.0 - ss(0.0, 0.25, t - next));
        if a <= 0.0 {
            continue;
        }
        let tilt = [-0.08, 0.1, -0.12][i];
        floor_print(arr, cam, &prints()[i], c, tilted(tilt), [1.22, 0.56], 0.9 * a);
        blots(arr, cam, c, t - tb, a, i, (r.t0 * 97.0) as u64 + 131 * i as u64);
        dust_ring(arr, cam, c, t - tb, 0.45, 12, 1.75, (tb * 60.0) as u64);
    }
    for &(tp, q, way, k) in &r.rolls {
        if t >= tp {
            let way = if way[0] * U[0] + way[1] * U[1] < 0.0 {
                [-way[0], -way[1]]
            } else {
                way
            };
            floor_print(
                arr,
                cam,
                &prints()[2],
                q,
                way,
                [0.72, 0.3],
                k * fade(tp, 2.4) * ss(0.0, 0.1, t - tp),
            );
        }
    }
    let Some(p) = r.pose(t, f.fs[1 - k].p).filter(|_| t < r.tb(AT[2]) + 0.2) else {
        return;
    };
    // the shadow, darker as it comes down, and its corners
    let near = 1.0 - (p.h / 7.0).clamp(0.0, 1.0);
    let foot = |m: f64| {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(u, v)| {
            px(
                cam,
                [
                    p.c[0] + U[0] * HALF_U * m * u + D[0] * HALF_D * m * v,
                    p.c[1] + U[1] * HALF_U * m * u + D[1] * HALF_D * m * v,
                ],
                0.0,
            )
        })
    };
    fill(arr, &foot(0.96), INK, 0.12 + 0.42 * near);
    if p.h > 0.05 {
        let snap = r
            .lock
            .iter()
            .flatten()
            .rev()
            .find(|l| t >= l.0)
            .map_or(9.0, |l| t - l.0);
        let m = if p.locked {
            1.0 + 0.22 * (1.0 - snap / 0.08).max(0.0)
        } else {
            1.22
        };
        let col = if p.locked && snap < 0.07 { WHITE } else { STAMP };
        let q = foot(m);
        for i in 0..4 {
            for j in [(i + 1) % 4, (i + 3) % 4] {
                let to = lerp_p(q[i], q[j], 0.24);
                line(arr, q[i], to, 4.6, INK, 0.85);
            }
            for j in [(i + 1) % 4, (i + 3) % 4] {
                let to = lerp_p(q[i], q[j], 0.235);
                line(arr, q[i], to, 2.6, col, 1.0);
            }
        }
    }
}

/// Wet ink thrown out by a blow at `c`, `age` seconds ago: drops in the air, then blots.
fn blots(arr: &mut Img<f32>, cam: &Cam, c: W2, age: f64, a: f64, i: usize, seed: u64) {
    let n = [11, 11, 20][i];
    for j in 0..n {
        let s = seed + 17 * j;
        let g = (j as f64 + 0.8 * rnd(s, 1)) / n as f64 * TAU;
        let d = dirv(g);
        // it starts at the rubber's edge and lands within a ball or two
        let (from, far) = (1.0, 0.35 + [0.7, 0.7, 1.15][i] * rnd(s, 2));
        let secs = 0.16 + 0.12 * rnd(s, 3);
        let u = (age / secs).clamp(0.0, 1.0);
        let q = [c[0] + d[0] * (from + far * u), c[1] + d[1] * (from + far * u)];
        if q[0].abs() > 2.95 || q[1].abs() > 2.95 {
            continue;
        }
        let r = 2.0 + 2.6 * rnd(s, 4) * rnd(s, 5) + if i == 2 { 0.8 } else { 0.0 };
        if u < 1.0 {
            let p = px(cam, q, 0.1 + 2.4 * u * (1.0 - u));
            oval(arr, p, r * 0.8, r, INK, 0.5);
            oval(arr, p, r * 0.6, r * 0.8, STAMP, 1.0);
        } else {
            let p = px(cam, q, 0.0);
            oval(arr, p, r + 1.6, 0.85 * r + 1.0, mix(STAMP, INK, 0.55), 0.8 * a);
            oval(arr, p, r + 0.8, 0.85 * r + 0.3, STAMP, 0.95 * a);
            oval(
                arr,
                (p.0 - 0.35 * r, p.1 - 0.4 * r),
                0.9,
                0.8,
                [255.0, 170.0, 170.0],
                0.9 * a,
            );
        }
    }
}

/// How deep the stamp is painted at `f.t`, if it is there.
pub(super) fn item(runs: &[Run], f: &FrameCtx<'_>, k: usize) -> Option<f64> {
    let p = at_t(runs, f.t)?.pose(f.t, f.fs[1 - k].p)?;
    Some(f.cam.depth(&[to_world(p.c[0], p.c[1], p.h + 0.5)])[0] - 0.9)
}

/// The stamp.
pub(super) fn draw(runs: &[Run], arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize) {
    let t = f.t;
    let Some(r) = at_t(runs, t) else { return };
    let Some(p) = r.pose(t, f.fs[1 - k].p) else { return };
    // it gives a little as it strikes
    let hit = r
        .blow
        .iter()
        .flatten()
        .rev()
        .find(|b| t >= b.0)
        .map_or(0.0, |b| (1.0 - (t - b.0) / 0.12).max(0.0));
    let give = 1.0 - 0.24 * hit;
    let corner = |u: f64, v: f64, h: f64| {
        px(
            f.cam,
            [
                p.c[0] + U[0] * HALF_U * u + D[0] * HALF_D * v,
                p.c[1] + U[1] * HALF_U * u + D[1] * HALF_D * v,
            ],
            p.h + h,
        )
    };
    let top = SOLE + BLOCK * give;
    // the speed of its fall
    if p.h > 0.3
        && let Some(&(tl, _)) = r.lock.iter().flatten().rev().find(|l| t >= l.0)
        && t > tl
    {
        let next = AT.iter().map(|&b| r.tb(b)).find(|&x| x >= t);
        if next.is_some_and(|x| x - t < FALL) {
            for i in -3..=3_i32 {
                let u = f64::from(i) / 3.0;
                let q = corner(u, -0.4, top + 1.0);
                line(
                    arr,
                    q,
                    (q.0, q.1 - 46.0 - 12.0 * rnd(i.unsigned_abs().into(), 3)),
                    2.0,
                    WHITE,
                    0.75,
                );
            }
        }
    }
    let quad = |v0: f64, h0: f64, v1: f64, h1: f64| {
        [
            corner(-1.0, v0, h0),
            corner(1.0, v0, h0),
            corner(1.0, v1, h1),
            corner(-1.0, v1, h1),
        ]
    };
    let whole = [
        corner(-1.0, -1.0, top),
        corner(1.0, -1.0, top),
        corner(1.0, 1.0, top),
        corner(1.0, 1.0, 0.0),
        corner(-1.0, 1.0, 0.0),
        corner(-1.0, 1.0, top),
    ];
    edge(arr, &whole, 4.4, INK, 1.0);
    // the rubber, wet with ink
    let rub = quad(1.0, SOLE, 1.0, 0.0);
    fill(arr, &rub, STAMP, 1.0);
    line(arr, rub[3], rub[2], 1.6, mix(STAMP, INK, 0.5), 1.0);
    // the block's front with its label, and its top
    let front = quad(1.0, top, 1.0, SOLE);
    fill(arr, &front, WOOD[2], 1.0);
    let flat = 1.0 - p.turn;
    let (a, b) = (0.5 - 0.5 * flat, 0.5 + 0.5 * flat);
    let side = |u: f64, v: f64| lerp_p(lerp_p(front[0], front[1], u), lerp_p(front[3], front[2], u), v);
    let plate = [
        side(0.02, lerp(0.04, 0.96, a)),
        side(0.98, lerp(0.04, 0.96, a)),
        side(0.98, lerp(0.04, 0.96, b)),
        side(0.02, lerp(0.04, 0.96, b)),
    ];
    plates()[p.label].lay(arr, plate, 1.0);
    let lid = quad(-1.0, top, 1.0, top);
    fill(arr, &lid, WOOD[1], 1.0);
    // its grain, its lit back edge, its dark front edge
    for v in [0.3, 0.55, 0.8] {
        let (a, b) = (lerp_p(lid[0], lid[3], v), lerp_p(lid[1], lid[2], v));
        line(arr, lerp_p(a, b, 0.06), lerp_p(a, b, 0.9 - 0.3 * v), 1.0, WOOD[2], 0.55);
    }
    line(arr, lid[0], lid[1], 2.0, WOOD[0], 1.0);
    line(arr, lid[0], lid[3], 1.4, WOOD[0], 0.8);
    line(arr, lid[3], lid[2], 1.4, WOOD[3], 0.9);
    handle(arr, px(f.cam, p.c, p.h + top), give);
}

/// The stamp's turned wooden handle, standing at `c`.
fn handle(arr: &mut Img<f32>, c: P2, give: f64) {
    let up = |y: f64| (c.0, c.1 - y * give);
    // its shadow on the block
    oval(arr, (c.0 + 5.0, c.1 + 1.5), 13.0, 6.0, INK, 0.3);
    let layers: [(f64, f64, f64); 7] = [
        (0.0, 11.0, 6.0),
        (4.0, 8.0, 4.6),
        (9.0, 6.0, 4.0),
        (15.0, 6.0, 4.0),
        (20.0, 8.0, 5.0),
        (26.0, 13.0, 9.5),
        (32.0, 14.0, 11.0),
    ];
    let fine = |y: f64| {
        let i = layers.iter().rposition(|l| l.0 <= y).unwrap_or(0).min(layers.len() - 2);
        let u = ((y - layers[i].0) / (layers[i + 1].0 - layers[i].0)).clamp(0.0, 1.0);
        (
            lerp(layers[i].1, layers[i + 1].1, u),
            lerp(layers[i].2, layers[i + 1].2, u),
        )
    };
    for pass in 0..2 {
        let mut y = 0.0;
        while y <= 32.0 {
            let (rx, ry) = fine(y);
            let q = up(y);
            if pass == 0 {
                oval(arr, q, rx + 2.0, ry + 2.0, INK, 1.0);
            } else {
                let brass = y < 3.0;
                let tone = |i: usize| {
                    if brass {
                        [[255.0, 236.0, 150.0], [226.0, 178.0, 70.0], [150.0, 104.0, 40.0]][i.min(2)]
                    } else {
                        WOOD[i]
                    }
                };
                oval(arr, q, rx, ry, tone(2), 1.0);
                oval(arr, (q.0 - 0.18 * rx, q.1), 0.76 * rx, 0.92 * ry, tone(1), 1.0);
            }
            y += 1.0;
        }
    }
    let q = up(33.0);
    oval(arr, (q.0 - 2.0, q.1 - 1.0), 10.5, 8.0, WOOD[1], 1.0);
    oval(arr, (q.0 - 4.5, q.1 - 4.0), 5.5, 3.4, WOOD[0], 1.0);
    oval(arr, (q.0 - 6.0, q.1 - 5.0), 2.0, 1.4, WHITE, 1.0);
}

/// What sticks to the enemy's glass: the ticket, then DENIED. `c`: the ball's middle on the picture, `rp` its radius.
pub(super) fn on_ball(runs: &[Run], arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize) {
    let t = f.t;
    let Some(r) = at_t(runs, t) else { return };
    let st = &f.fs[1 - k];
    if !st.vis || r.cut(t) {
        return;
    }
    let c = px(f.cam, st.p, R + st.lift);
    let b = (t - r.t0) / r.beat;
    let hit = r.blow[2].is_some_and(|x| x.2 && t >= x.0);
    let flat = matches!(foe(runs, t), Some(Under::Flat(_, _, true)));
    if hit {
        let life = AT[2] + 3.4;
        if b < life + 0.5 {
            let a = 1.0 - ss(life, life + 0.5, b);
            if flat {
                on_glass().draw(arr, (c.0, c.1 + 9.0), (1.0, 0.6), 0.0, a);
            } else {
                on_glass().lean(arr, (c.0, c.1 - 3.0), -0.16, a);
            }
        }
        return;
    }
    if (0.0..AT[2]).contains(&b) && !flat {
        // it slaps on, big at first
        let k = 1.0 + 1.2 * (1.0 - b / 0.22).max(0.0);
        let q = (c.0 + 1.0, c.1 - 12.0);
        if k > 1.01 {
            ticket().draw(arr, q, (k, k), 0.12, 1.0);
        } else {
            ticket().lean(arr, q, 0.12, 1.0);
        }
        if b < 0.4 {
            star(
                arr,
                (c.0, c.1 - 13.0),
                14.0,
                30.0,
                7,
                b / 0.4,
                (r.t0 * 60.0) as u64,
                WHITE,
            );
        }
    }
}

/// The refused attack: a crumpled ball of paper drops out of the enemy, bounces twice and lies there.
pub(super) fn paper(runs: &[Run], arr: &mut Img<f32>, f: &FrameCtx<'_>) {
    let Some((r, (tr, at))) = at_t(runs, f.t).and_then(|r| r.refuse.map(|x| (r, x))) else {
        return;
    };
    let a = f.t - tr;
    let life = 3.2 * r.beat;
    if !(0.0..life).contains(&a) {
        return;
    }
    let (secs, up) = (0.3, [1.5, 0.6, 0.0]);
    let i = ((a / secs) as usize).min(2);
    let u = if i < 2 { a / secs - i as f64 } else { 0.0 };
    let far = 0.7 + 0.85 * (1.0 - dmath::exp(-3.0 * a));
    let q = [
        at[0] + D[0] * far - U[0] * 0.3 * far,
        at[1] + D[1] * far - U[1] * 0.3 * far,
    ];
    let q = [q[0].clamp(-2.8, 2.8), q[1].clamp(-2.8, 2.8)];
    let c = px(f.cam, q, 0.22 + up[i] * 4.0 * u * (1.0 - u));
    let s = px(f.cam, q, 0.0);
    let fade = 1.0 - ss(life - 0.3, life, a);
    oval(arr, (s.0 + 1.0, s.1 + 1.0), 9.0, 5.5, INK, 0.4 * fade);
    let turn = if i < 2 { a * 9.0 } else { 0.6 * 9.0 };
    let pts: Vec<P2> = (0..9)
        .map(|j| {
            let g = f64::from(j) / 9.0 * TAU + turn;
            let rr = 8.6 + 2.4 * rnd(j as u64, 7);
            (c.0 + rr * dmath::cos(g), c.1 + rr * dmath::sin(g))
        })
        .collect();
    edge(arr, &pts, 2.4, INK, fade);
    fill(arr, &pts, PAPER_LIGHT, fade);
    // its creases and its red ink
    for j in 0..4 {
        let (p, q) = (pts[(2 * j + 1) % 9], pts[(2 * j + 5) % 9]);
        line(arr, lerp_p(p, c, 0.25), lerp_p(q, c, 0.55), 1.2, PAPER_SHADE, fade);
    }
    // the bit of DENIED that shows on it
    let d = dirv(turn + 0.7);
    for s in [-2.4, 1.2] {
        let p = |u: f64| (c.0 + d[0] * u - d[1] * s, c.1 + d[1] * u + d[0] * s);
        line(arr, p(-4.0), p(3.5), 1.6, STAMP, 0.9 * fade);
    }
}

/// Over everything: the blows' stars.
pub(super) fn over(runs: &[Run], arr: &mut Img<f32>, f: &FrameCtx<'_>) {
    let t = f.t;
    let Some(r) = at_t(runs, t) else { return };
    for (i, b) in r.blow.iter().enumerate() {
        let Some((tb, c, _)) = *b else { continue };
        let a = t - tb;
        if (0.0..0.22).contains(&a) {
            let q = px(f.cam, c, 0.0);
            star(
                arr,
                q,
                46.0,
                if i == 2 { 96.0 } else { 72.0 },
                14,
                a / 0.22,
                (tb * 60.0) as u64,
                WHITE,
            );
        }
    }
}
