//! WORD STEPS (`bf_sim::brain::voice::steps`) in the picture, in karaoke neon: on each note the Voice sings, a word
//! block rises out of the floor in front of the enemy, DO RE MI FA SO LA TI and the big gold DO!, each a step higher
//! than the last, a dark box rimmed in cyan neon with its word in pale neon letters on the front. The enemy is
//! pushed up the stair a hop a beat, and each block it lands on lights up pink, its letters turned to pink-and-white
//! neon, spitting sparks. Half a beat after it lands on DO!, every block bursts into its own flying letters and the
//! enemy falls through to the floor in a gold shock. The notes it sings float up over the Voice, climbing as the
//! scale climbs, cyan, then pink, then gold.
//!
//! The blocks stand where the engine lays them; how high they stand and how high the enemy is on them is the
//! picture's, from the engine's numbers ([`RISE`], the beat).

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_picture::bold::{floor, light};
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::doowop::{burst, fit, word};
use super::{D, U, W2, WHITE, mix, rnd, ss, vfx};
use vfx::P2;

// ------------------------------------------------------------------ the engine's numbers (keep in step)

/// Blocks in the stair, and their words.
const BLOCKS: usize = 8;
const NOTES: [&str; BLOCKS] = ["DO", "RE", "MI", "FA", "SO", "LA", "TI", "DO!"];
/// Beats after a note that the enemy lands on its block; beats from the first note to the enemy hitting the floor.
const ON: f64 = 0.25;
const DROP: f64 = 8.45;
/// How much higher each block stands than the last.
const RISE: f64 = 0.3;

// ------------------------------------------------------------------ the picture's

/// A block's size along the stair (the big one's), and across it.
const LONG: f64 = 0.52;
const LONG_BIG: f64 = 0.6;
const ACROSS: f64 = 0.7;
/// How high the enemy's hops go above the straight line between the blocks (the first, off the floor, higher).
const HOP: f64 = 0.3;
const HOP_IN: f64 = 0.45;
/// Seconds a block takes to light, to vanish when it bursts; a burst letter's flight; a broken stair's fall.
const LIGHT: f64 = 0.06;
const POP: f64 = 0.08;
const FLY: f64 = 0.85;
const FALL: f64 = 0.25;
/// Seconds a sung note floats up over the Voice; the gold shock's life.
const SUNG: f64 = 0.95;
const SHOCK: f64 = 0.6;

const DARK_FRONT: V3 = [23.0, 16.0, 40.0];
const DARK_TOP: V3 = [14.0, 8.0, 34.0];
const CYAN: V3 = [70.0, 190.0, 255.0];
const PINK: V3 = [255.0, 70.0, 200.0];
const GOLD: V3 = [255.0, 210.0, 60.0];
/// The sung notes' colours, low to high.
const SUNG_COL: [V3; BLOCKS] = [CYAN, CYAN, CYAN, PINK, PINK, PINK, GOLD, GOLD];

/// How high block `i` stands.
fn height(i: usize) -> f64 {
    RISE * (i + 1) as f64
}

fn add(a: W2, b: W2) -> W2 {
    [a[0] + b[0], a[1] + b[1]]
}

fn mul(a: W2, s: f64) -> W2 {
    [a[0] * s, a[1] * s]
}

// ------------------------------------------------------------------ the fight's events

/// One WORD STEPS.
#[derive(Clone, Debug)]
pub(super) struct Run {
    /// When the enemy's first hop leaves, the first note, the beat.
    t_go: f64,
    t0: f64,
    beat: f64,
    /// The stair's way and its blocks.
    way: W2,
    at: [W2; BLOCKS],
    /// When each note was sung and each block landed on.
    sung: [Option<f64>; BLOCKS],
    landed: [Option<f64>; BLOCKS],
    /// When the blocks burst (or, broken off, vanished), and where and when it hit the floor.
    burst: Option<f64>,
    broke: Option<f64>,
    drop: Option<(f64, W2)>,
    end: Option<f64>,
}

/// Reads one event of the Voice's into the runs.
pub(super) fn read(runs: &mut Vec<Run>, e: &Event) {
    let t = e.t;
    match e.kind.as_str() {
        "vw_start" => {
            runs.push(Run {
                t_go: e.f(3),
                t0: e.f(4),
                beat: e.f(5).max(0.1),
                way: [e.f(6), e.f(7)],
                at: std::array::from_fn(|i| [e.f(10 + 2 * i), e.f(11 + 2 * i)]),
                sung: [None; BLOCKS],
                landed: [None; BLOCKS],
                burst: None,
                broke: None,
                drop: None,
                end: None,
            });
        }
        _ => {
            let Some(r) = runs.last_mut() else {
                return;
            };
            if r.end.is_some() {
                return;
            }
            match e.kind.as_str() {
                "vw_note" => r.sung[e.i(3).clamp(0, BLOCKS as i64 - 1) as usize] = Some(t),
                "vw_land" => r.landed[e.i(3).clamp(0, BLOCKS as i64 - 1) as usize] = Some(t),
                "vw_burst" => r.burst = Some(t),
                "vw_drop" => r.drop = Some((t, [e.f(3), e.f(4)])),
                "vw_break" => {
                    r.broke = Some(t);
                    r.end = Some(t);
                }
                "vw_end" => r.end = Some(t),
                _ => {}
            }
        }
    }
}

impl Run {
    /// Beat `b` after the first note.
    fn tb(&self, b: f64) -> f64 {
        self.t0 + b * self.beat
    }

    /// When the blocks go: they burst, or the stair broke off, or the fight ended on it.
    fn gone(&self) -> Option<f64> {
        self.burst.or(self.broke).or(self.end)
    }

    /// Whether anything of it is on the screen at `t`.
    fn shown(&self, t: f64) -> bool {
        let last = self
            .gone()
            .map_or(self.tb(DROP), |g| g.max(self.drop.map_or(g, |d| d.0)));
        self.t_go <= t && t < last + FLY.max(SHOCK).max(SUNG) + 0.05
    }

    /// How far block `i` has risen at `t` (0 to 1), and how much of it is left (1, then 0 as it goes).
    fn block(&self, i: usize, t: f64) -> (f64, f64) {
        let Some(tn) = self.sung[i] else {
            return (0.0, 0.0);
        };
        let grow = ss(tn - 0.1 * self.beat, tn + 0.2 * self.beat, t);
        let left = self.gone().map_or(1.0, |g| 1.0 - ss(g, g + POP, t));
        (grow, left)
    }

    /// How lit block `i` is at `t`.
    fn lit(&self, i: usize, t: f64) -> f64 {
        self.landed[i].map_or(0.0, |tl| ss(tl - 0.02, tl + LIGHT, t))
    }

    /// How high the enemy is at `t` on the stair, if it is on it.
    fn lift_at(&self, t: f64) -> Option<f64> {
        if t < self.t_go {
            return None;
        }
        // the stair broke off (or the fight ended on it): it drops from where it was
        if let Some(tb) = self.broke.or(if self.burst.is_none() { self.end } else { None }) {
            if t >= tb {
                let h = self.climb(tb);
                let q = (t - tb) / FALL;
                return (q < 1.0).then_some(h * (1.0 - q * q));
            }
            return Some(self.climb(t));
        }
        // it falls through the burst blocks to the floor
        if let Some(tb) = self.burst
            && t >= tb
        {
            let td = self.drop.map_or(self.tb(DROP), |d| d.0);
            let q = ((t - tb) / (td - tb).max(1e-6)).clamp(0.0, 1.0);
            return (t < td).then(|| height(BLOCKS - 1) * (1.0 - q * q));
        }
        if self.end.is_some_and(|te| t >= te) {
            return None;
        }
        Some(self.climb(t))
    }

    /// How high the enemy is at `t` on its way up: hopping onto the first block, then from block to block, each hop
    /// a beat, landing just after each note.
    fn climb(&self, t: f64) -> f64 {
        let land = |i: usize| self.tb(i as f64 + ON);
        if t < land(0) {
            let u = ((t - self.t_go) / (land(0) - self.t_go).max(1e-6)).clamp(0.0, 1.0);
            return height(0) * u + HOP_IN * 4.0 * u * (1.0 - u);
        }
        for i in 0..BLOCKS - 1 {
            if t < land(i + 1) {
                let u = ((t - land(i)) / self.beat).clamp(0.0, 1.0);
                return height(i) + (height(i + 1) - height(i)) * u + HOP * 4.0 * u * (1.0 - u);
            }
        }
        height(BLOCKS - 1)
    }

    /// Block `i`'s half sizes across the screen (U) and toward the camera (D).
    fn half(&self, i: usize) -> (f64, f64) {
        let long = if i + 1 == BLOCKS { LONG_BIG } else { LONG };
        let across_u = self.way[0] * U[0] + self.way[1] * U[1];
        if across_u.abs() > 0.5 {
            (long / 2.0, ACROSS / 2.0)
        } else {
            (ACROSS / 2.0, long / 2.0)
        }
    }

    /// Its neon colour at `t`: cyan, pink once stood on, gold for the big one.
    fn neon(&self, i: usize, t: f64) -> V3 {
        let lit = self.lit(i, t);
        let on = if i + 1 == BLOCKS { GOLD } else { PINK };
        mix(CYAN, on, lit)
    }
}

/// How high the enemy stands on the stair at `t`, if a WORD STEPS carries it.
pub(super) fn lift(runs: &[Run], t: f64) -> Option<f64> {
    runs.iter().rev().find(|r| r.t_go <= t).and_then(|r| r.lift_at(t))
}

/// How the Voice bobs on the beat while it sings the scale, at `t` (0 when it is not singing).
pub(super) fn bob(runs: &[Run], t: f64) -> f64 {
    runs.iter()
        .find(|r| r.t0 <= t && t < r.tb(BLOCKS as f64) && r.broke.is_none_or(|b| t < b))
        .map_or(0.0, |r| 0.07 * dmath::sin(dmath::PI * (t - r.t0) / r.beat).abs())
}

// ------------------------------------------------------------------ the floor

/// The floor under WORD STEPS at `c.t`: each block's light, a shade where it stands, and the gold shock where the
/// enemy hits the floor.
pub(super) fn canvas(runs: &[Run], p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>) {
    let t = c.t.min(p.t_ko);
    for r in runs.iter().filter(|r| r.shown(t)) {
        for i in 0..BLOCKS {
            let (grow, left) = r.block(i, t);
            let k = grow * left;
            if k <= 0.01 {
                continue;
            }
            let q = r.at[i];
            let lit = r.lit(i, t);
            floor::disc(ic, c, q[0], q[1], 0.55, light(r.neon(i, t)), (0.25 + 0.3 * lit) * k);
            floor::shade(ic, c, q[0], q[1], 0.3, 0.35 * k);
        }
        if let Some((td, q)) = r.drop {
            let age = t - td;
            if (0.0..SHOCK).contains(&age) {
                let u = age / SHOCK;
                let rad = 0.3 + 2.0 * (1.0 - (1.0 - u) * (1.0 - u));
                floor::ring(ic, c, q[0], q[1], rad, 0.14, light(GOLD), 1.1 * (1.0 - u));
                if u < 0.35 {
                    floor::disc(ic, c, q[0], q[1], 0.9, light(GOLD), 0.8 * (1.0 - u / 0.35));
                }
            }
        }
    }
}

// ------------------------------------------------------------------ over the ring

/// A line of neon tube: a soft wide stroke of its colour and a bright core.
fn tube(arr: &mut Img<f32>, depth: &Img<f32>, a: P2, b: P2, z: f64, col: V3, k: f64) {
    vfx::seg(arr, depth, a, b, z, 3.0, col, 0.4 * k);
    vfx::seg(arr, depth, a, b, z, 1.0, mix(col, WHITE, 0.55), 0.95 * k);
}

/// WORD STEPS over the ring at `f.t`: the blocks (the far ones first), their words and sparks, the letters they
/// burst into, the gold shock's rays, and the notes the Voice sings.
pub(super) fn over(
    runs: &[Run],
    p: &PictureCtx,
    k: usize,
    f: &FrameCtx<'_>,
    fr: &mut Frame,
    arr: &mut Img<f32>,
    depth: &mut Img<f32>,
) {
    let t = f.t.min(p.t_ko);
    let cam = f.cam;
    for r in runs.iter().filter(|r| r.shown(t)) {
        // the blocks, far first
        let mut order: Vec<(f64, usize)> = (0..BLOCKS)
            .map(|i| {
                let q = r.at[i];
                (vfx::at(cam, q[0], q[1], 0.0).z, i)
            })
            .collect();
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, i) in order {
            let (grow, left) = r.block(i, t);
            if grow <= 0.01 || left <= 0.01 {
                continue;
            }
            let h = height(i) * grow;
            let (hu, hd) = r.half(i);
            let c = r.at[i];
            let pt = |u: f64, d: f64, y: f64| {
                let q = add(c, add(mul(U, u), mul(D, d)));
                vfx::at(cam, q[0], q[1], y)
            };
            let mid = pt(0.0, hd, h * 0.5);
            if mid.ppu <= 0.0 {
                continue;
            }
            let z = mid.z;
            let a = left;
            let lit = r.lit(i, t);
            let col = r.neon(i, t);
            let big = i + 1 == BLOCKS;
            // the front face, then the top
            let front = [pt(-hu, hd, 0.0).s, pt(hu, hd, 0.0).s, pt(hu, hd, h).s, pt(-hu, hd, h).s];
            let top = [pt(-hu, -hd, h).s, pt(hu, -hd, h).s, pt(hu, hd, h).s, pt(-hu, hd, h).s];
            let face = mix(DARK_FRONT, col, 0.08 + 0.1 * lit);
            vfx::poly(arr, depth, &front, z, face, 0.95 * a);
            vfx::poly(arr, depth, &top, z, mix(DARK_TOP, col, 0.12 + 0.18 * lit), 0.95 * a);
            // the neon rims: round the top, down the front corners and along the floor
            let flick = if lit > 0.5 {
                0.85 + 0.15 * rnd(i as u64 * 31 + (t * 30.0) as u64, 7)
            } else {
                1.0
            };
            let kr = a * (0.6 + 0.4 * lit) * flick;
            for j in 0..4 {
                tube(arr, depth, top[j], top[(j + 1) % 4], z, col, kr);
            }
            tube(arr, depth, front[0], front[3], z, col, kr);
            tube(arr, depth, front[1], front[2], z, col, kr);
            tube(arr, depth, front[0], front[1], z, col, 0.7 * kr);
            fr.glow(
                mid.s.0,
                mid.s.1,
                (hu * 2.0 + 0.5) * mid.ppu * 0.6,
                col,
                a * (0.2 + 0.35 * lit) * if big { 1.5 } else { 1.0 },
            );
            // its word on the front, pale neon until it is stood on, then pink and white (the big one gold)
            let sc = if big && h * mid.ppu > 15.0 { 2 } else { 1 };
            let ink = if lit > 0.5 {
                if big {
                    [[255.0, 255.0, 230.0], [255.0, 242.0, 150.0], [255.0, 214.0, 70.0]]
                } else {
                    [WHITE, [255.0, 214.0, 244.0], [255.0, 150.0, 226.0]]
                }
            } else {
                [[176.0, 224.0, 255.0], [160.0, 210.0, 250.0], [140.0, 196.0, 244.0]]
            };
            let out = if lit > 0.5 {
                if big {
                    [255.0, 120.0, 20.0]
                } else {
                    [255.0, 40.0, 170.0]
                }
            } else {
                [20.0, 70.0, 140.0]
            };
            if grow > 0.6 {
                word(
                    arr,
                    depth,
                    NOTES[i],
                    mid.s,
                    z - 0.01,
                    sc,
                    ink,
                    out,
                    a * ss(0.6, 0.9, grow),
                    None,
                );
            }
            // a lit block spits sparks upward, a few at a time
            if let Some(tl) = r.landed[i] {
                let per = 0.18 * r.beat;
                let life = 0.5;
                let first = ((t - tl - life) / per).floor().max(0.0) as i64;
                let last = ((t - tl) / per).floor() as i64;
                for m in first..=last {
                    let seed = i as u64 * 97 + m as u64 * 13 + 5;
                    let ts = tl + m as f64 * per + rnd(seed, 1) * per * 0.5;
                    let age = t - ts;
                    if !(0.0..life).contains(&age) {
                        continue;
                    }
                    let u = age / life;
                    let off = [(rnd(seed, 2) * 2.0 - 1.0) * hu, (rnd(seed, 3) * 2.0 - 1.0) * hd];
                    let base = add(c, add(mul(U, off[0]), mul(D, off[1])));
                    let y = h + 0.04 + 0.75 * u - 0.3 * u * u;
                    let drift = (rnd(seed, 7) * 2.0 - 1.0) * 0.25 * u;
                    let q = vfx::at(cam, base[0] + drift * U[0], base[1] + drift * U[1], y);
                    let tail = vfx::at(cam, base[0], base[1], (y - 0.12).max(h));
                    let fade = (1.0 - u) * a;
                    let sp = if big { GOLD } else { [255.0, 140.0, 230.0] };
                    vfx::streak(arr, depth, tail.s, q.s, q.z, sp, 0.9 * fade);
                    vfx::dot(arr, depth, q.s, q.z, WHITE, 0.8 * fade);
                }
            }
        }
        // the burst: every block's letters fly out of it
        if let Some(tb) = r.burst {
            let age = t - tb;
            if (0.0..FLY).contains(&age) {
                let u = age / FLY;
                for i in (0..BLOCKS).filter(|&i| r.sung[i].is_some()) {
                    let big = i + 1 == BLOCKS;
                    let col = if big { GOLD } else { PINK };
                    let c = r.at[i];
                    let h0 = height(i) * 0.6;
                    let flash = vfx::at(cam, c[0], c[1], h0);
                    if flash.ppu <= 0.0 {
                        continue;
                    }
                    if u < 0.3 {
                        burst(
                            arr,
                            depth,
                            flash.s,
                            flash.z - 0.2,
                            u / 0.3,
                            8,
                            14.0,
                            col,
                            i as f64 * 0.7,
                        );
                        fr.glow(flash.s.0, flash.s.1, 22.0, col, 0.8 * (1.0 - u / 0.3));
                    }
                    for (j, ch) in NOTES[i].chars().enumerate() {
                        let seed = i as u64 * 41 + j as u64 * 7 + 3;
                        let ang = TAU * rnd(seed, 1);
                        let speed = 1.3 + 0.9 * rnd(seed, 2);
                        let up = 2.2 + 1.2 * rnd(seed, 3);
                        let s = age;
                        let y = (h0 + up * s - 5.0 * s * s).max(0.0);
                        let q = add(c, [dmath::cos(ang) * speed * s, dmath::sin(ang) * speed * s]);
                        let at = vfx::at(cam, q[0], q[1], y);
                        if at.ppu <= 0.0 {
                            continue;
                        }
                        let ink = if big {
                            [[255.0, 255.0, 230.0], [255.0, 242.0, 150.0], [255.0, 214.0, 70.0]]
                        } else {
                            [WHITE, [255.0, 214.0, 244.0], [255.0, 150.0, 226.0]]
                        };
                        let out = if big {
                            [255.0, 120.0, 20.0]
                        } else {
                            [255.0, 40.0, 170.0]
                        };
                        let a = 1.0 - ss(0.55, 1.0, u);
                        let st = ch.to_string();
                        word(arr, depth, &st, fit(at.s, &st, 2), at.z - 0.2, 2, ink, out, a, None);
                        fr.glow(at.s.0, at.s.1, 9.0, col, 0.35 * a);
                    }
                }
            }
        }
        // the gold shock where it hits the floor
        if let Some((td, q)) = r.drop {
            let age = t - td;
            if (0.0..SHOCK).contains(&age) {
                let u = age / SHOCK;
                let c = vfx::at(cam, q[0], q[1], 0.05);
                fr.glow(c.s.0, c.s.1, c.ppu * (1.2 + 1.2 * u), GOLD, 0.9 * (1.0 - u));
                let rays = 12;
                for n in 0..rays {
                    let a0 = TAU * n as f64 / rays as f64 + 0.2;
                    let (r0, r1) = (0.35 + 1.2 * u, 0.6 + 1.8 * (1.0 - (1.0 - u) * (1.0 - u)));
                    let dir = [dmath::cos(a0), dmath::sin(a0)];
                    let a = vfx::at(cam, q[0] + dir[0] * r0, q[1] + dir[1] * r0, 0.08);
                    let b = vfx::at(cam, q[0] + dir[0] * r1, q[1] + dir[1] * r1, 0.08 + 0.25 * (1.0 - u));
                    let col = if n % 2 == 0 { GOLD } else { PINK };
                    vfx::streak(arr, depth, a.s, b.s, b.z, col, 1.3 * (1.0 - u));
                }
            }
        }
        // the notes it sings float up over it, each a little higher than the last
        let me = &f.fs[k];
        let head = vfx::at(cam, me.p[0], me.p[1], R + me.lift);
        if head.ppu <= 0.0 {
            continue;
        }
        let top = head.s.1 - R * head.ppu;
        for i in 0..BLOCKS {
            let Some(tn) = r.sung[i] else {
                continue;
            };
            let age = t - tn;
            if !(0.0..SUNG).contains(&age) {
                continue;
            }
            let u = age / SUNG;
            let big = i + 1 == BLOCKS;
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let q = (
                head.s.0 + side * (6.0 + 10.0 * u),
                top - 14.0 - 3.0 * i as f64 - 22.0 * u,
            );
            let col = SUNG_COL[i];
            let a = (1.0 - ss(0.6, 1.0, u)) * ss(0.0, 0.06, u);
            let sc = if big { 3 } else { 2 };
            let ink = [WHITE, mix(col, WHITE, 0.45), col];
            let out = mix(col, [0.0, 0.0, 0.0], 0.35);
            fr.glow(q.0, q.1, 14.0 * sc as f64, col, 0.4 * a);
            word(arr, depth, NOTES[i], fit(q, NOTES[i], sc), 0.0, sc, ink, out, a, None);
        }
    }
}
