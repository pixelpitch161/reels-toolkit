//! CHAIR REACTION on the picture (`bf_sim::brain::alto_clarinet::reaction`): nine folded chairs clack up out of the
//! floor round the ring, numbered 9 to 1, each bigger than the last; the clarinet sits down on the smallest; they go
//! over like dominoes, and the biggest teeters, turns, and comes down on the enemy.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;

use super::super::mesh::{Pose, Turn, add, cross, mul, unit};
use super::super::paint::{self, PAPER};
use super::super::seats::{self, Folding};
use super::{Hold, Mark, Stage, UP, W2, arc, dir, mix2, part, pop, seed, ss, two, world};

// the engine's numbers
const N: usize = 9;
const TALL: f64 = 2.0;
const OPEN: [f64; N] = [0.0, 0.17, 0.33, 0.5, 0.67, 0.83, 1.0, 1.17, 1.33];
const SIT: f64 = 1.5;
const TIP: [f64; N] = [2.0, 3.0, 4.0, 4.5, 5.0, 5.25, 5.5, 5.75, 6.0];
const LOCK: f64 = 6.5;
const CRASH: f64 = 7.0;
/// Degrees over at which a chair touches the next one, and at which it lies on it.
const TOUCH: f64 = 33.0;
const LIE: f64 = 77.0;
/// The biggest, teetering, and down.
const TEETER: f64 = 13.0;
const DOWN: f64 = 86.0;
/// When the first one leaves, how much later each next one does, and how long one takes: up on its feet with a clack,
/// and down into the floor it came from (beats).
const LEAVES: f64 = CRASH + 0.45;
const NEXT: f64 = 0.07;
const RISE: f64 = 0.22;
const SINK: f64 = 0.20;
/// The shade over a chair that lies.
const SHADE: V3 = [10.0, 30.0, 34.0];
/// How long the biggest one pins an enemy it hit square, and how long that one then takes to where it is (seconds).
const PIN: f64 = 0.17;
const FREE: f64 = 0.13;

#[derive(Clone, Copy, Debug)]
struct Chair {
    at: W2,
    way: W2,
    big: f64,
}

/// One CHAIR REACTION.
#[derive(Clone, Debug)]
pub struct Show {
    pub t0: f64,
    pub t_end: f64,
    beat: f64,
    row: [Chair; N],
    lean: Option<(W2, W2)>,
    crash: Option<(f64, i64)>,
    clips: Vec<(f64, usize, W2)>,
    /// When the chairs begin to go away (beats).
    leaves: f64,
}

pub fn read(mine: &[&Event]) -> Vec<Show> {
    let mut out: Vec<Show> = Vec::new();
    for e in mine {
        if e.kind == "ac_row" {
            let beat = e.f(4).max(0.05);
            out.push(Show {
                t0: e.f(3),
                t_end: e.f(3) + 8.0 * beat,
                beat,
                row: std::array::from_fn(|i| Chair {
                    at: two(e, 2 + 5 * i),
                    way: two(e, 4 + 5 * i),
                    big: e.f(9 + 5 * i),
                }),
                lean: None,
                crash: None,
                clips: Vec::new(),
                leaves: LEAVES,
            });
            continue;
        }
        let Some(s) = out.last_mut() else { continue };
        match e.kind.as_str() {
            "ac_lean" => s.lean = Some((two(e, 0), two(e, 2))),
            "ac_crash" => s.crash = Some((e.t, e.i(5))),
            "ac_clip" => s.clips.push((e.t, e.i(3).max(0) as usize, two(e, 1))),
            "ac_rend" => {
                s.t_end = e.t;
                s.leaves = ((e.t - s.t0) / s.beat).min(LEAVES);
            }
            _ => {}
        }
    }
    out
}

/// A folded chair with its number on both sides.
fn numbered(i: usize, dents: u8) -> super::super::mesh::Mesh {
    let mut m = seats::folding(Folding {
        shut: 1.0,
        dents,
        ..Folding::default()
    });
    let what = [N - i].map(|n| n.to_string()).concat();
    let x = [1.0, 0.0, 0.0];
    seats::letters(&mut m, &what, [0.0, 0.72, 0.21], x, UP, 0.085, seats::CREAM);
    seats::letters(&mut m, &what, [0.0, 1.30, -0.10], mul(x, -1.0), UP, 0.085, seats::CREAM);
    m
}

impl Show {
    fn b(&self, t: f64) -> f64 {
        (t - self.t0) / self.beat
    }

    /// How far over chair `i` is at beat `b` (degrees).
    fn over(&self, i: usize, b: f64) -> f64 {
        if b < TIP[i] {
            // it rocks a little when the one before it opened, and trembles while the first ones go
            let since = b - OPEN[i] - 0.22;
            return 5.0 * dmath::exp(-6.0 * since.max(0.0)) * dmath::sin(since.max(0.0) * 22.0);
        }
        if i + 1 < N {
            let next = TIP[i + 1];
            let hit = (next - TIP[i]).min(0.34);
            let u = part(TIP[i], TIP[i] + hit, b);
            let knock =
                5.0 * arc(part(TIP[i] + hit, TIP[i] + hit + 0.22, b)) * f64::from(u8::from(next - TIP[i] > 0.4));
            let on = part(next, next + 0.42, b);
            return TOUCH * u * u - knock + (LIE - TOUCH) * on * on;
        }
        // the biggest: rocks forward, back, and forward for good
        if b < LOCK {
            let u = (b - TIP[i]) / (LOCK - TIP[i]);
            return TEETER * dmath::sin(u * 1.5 * PI) * (0.6 + 0.4 * u);
        }
        let u = part(LOCK, CRASH, b);
        let bounce = 7.0 * arc(part(CRASH, CRASH + 0.22, b));
        // it takes its time, and then it does not
        let late = part(0.5, 1.0, u);
        -TEETER + (TEETER + 14.0) * ss(0.0, 0.55, u) + (DOWN - 14.0) * late * late * late - bounce
    }

    /// When chair `i` leaves (beats): the one that fell first is the first to get up.
    fn leave(&self, i: usize) -> f64 {
        self.leaves + NEXT * i as f64
    }

    /// Until when any of them is on the picture.
    fn t_gone(&self) -> f64 {
        self.t0 + (self.leave(N - 1) + RISE + SINK) * self.beat
    }

    /// Where chair `i` stands and which way it faces at beat `b`.
    fn stands(&self, i: usize, b: f64) -> (W2, W2) {
        let c = self.row[i];
        if i + 1 < N || b < LOCK {
            return (c.at, c.way);
        }
        let Some((at, way)) = self.lean else {
            return (c.at, c.way);
        };
        // round on one foot, to them
        let u = ss(LOCK, LOCK + 0.2, b);
        let (a, z) = (dir(c.way), dir(way));
        let w = super::ring_of(unit(add(mul(a, 1.0 - u), add(mul(z, u), [1e-6, 0.0, 0.0]))));
        (mix2(c.at, at, u), w)
    }

    fn pose(&self, i: usize, b: f64) -> Pose {
        let c = self.row[i];
        let (at, way) = self.stands(i, b);
        let w = dir(way);
        // it falls about the edge of its feet on that side
        let foot = [0.0, 0.0, 0.12];
        let off = self.leave(i);
        let back = part(off, off + RISE, b);
        let over = self.over(i, b.min(off)) * (1.0 - back * back) - 7.0 * arc(part(off + RISE, off + RISE + 0.1, b));
        let tilt = Turn::about(unit(cross(UP, w)), over);
        // up out of the floor with a clack, and back into it
        let up = part(OPEN[i], OPEN[i] + 0.20, b);
        let down = part(off + RISE, off + RISE + SINK, b);
        let sink = -2.1 * c.big * (1.0 - pop(up) + down * down);
        let mut q = Pose::new(
            add(world(at, sink), mul(w, 0.12 * c.big)),
            tilt.after(Turn::facing(w)),
            c.big,
        )
        .pivot(foot);
        if i + 1 == N && (LOCK..LOCK + 0.2).contains(&b) {
            q.at[1] += 0.25 * arc(part(LOCK, LOCK + 0.2, b));
        }
        q
    }

    pub fn stage(&self, _p: &PictureCtx, _k: usize, t: f64, out: &mut Stage) {
        if t < self.t0 || t >= self.t_gone() {
            return;
        }
        let b = self.b(t);
        for i in 0..N {
            let off = self.leave(i);
            if b < OPEN[i] || OPEN[i] >= self.leaves {
                continue;
            }
            let since = b - off - RISE;
            if (0.0..0.4).contains(&since) {
                out.marks.push(Mark::Dust {
                    at: world(self.stands(i, b).0, 0.0),
                    u: since / 0.4,
                    r: 14.0 + 16.0 * self.row[i].big,
                    seed: seed(self.t0) + 20 + i as u64,
                });
            }
            if b >= off + RISE + SINK {
                continue;
            }
            let q = self.pose(i, b);
            let since = b - OPEN[i] - 0.12;
            if (0.0..0.4).contains(&since) {
                out.marks.push(Mark::Dust {
                    at: world(self.row[i].at, 0.0),
                    u: since / 0.4,
                    r: 14.0 + 16.0 * self.row[i].big,
                    seed: seed(self.t0) + i as u64,
                });
            }
            // a note jumps off each one as it goes
            let u = (b - TIP[i]) / 0.9;
            if (0.0..1.0).contains(&u) && TIP[i] < self.leaves {
                out.marks.push(Mark::Note {
                    at: world(self.row[i].at, TALL * self.row[i].big + 0.3 + 0.9 * u),
                    col: if i % 2 == 0 { seats::BRASS } else { PAPER },
                    a: 1.0 - ss(0.6, 1.0, u),
                    big: 1.3,
                });
            }
            let dents = if i + 1 == N && b >= CRASH { 1 } else { 0 };
            out.put(numbered(i, dents), q, if i + 1 == N { 2 } else { 1 });
            // the fallen ones are in the shade, so the one that falls next stands out
            let lies = part(45.0, LIE, self.over(i, b)) * (1.0 - part(off, off + RISE, b));
            if i + 1 < N
                && lies > 0.0
                && let Some(last) = out.pieces.last_mut()
            {
                last.tint = Some((SHADE, 0.42 * lies));
            }
        }
        for &(tc, i, at) in &self.clips {
            let age = t - tc;
            if (0.0..0.4).contains(&age) {
                let c = add(world(at, 0.8), mul(dir(self.row[i.min(N - 1)].way), -0.3));
                if age < 0.1 {
                    out.marks.push(Mark::Star {
                        at: c,
                        r: 32.0,
                        u: age / 0.1,
                        turn: 0.3,
                    });
                }
                out.marks.push(Mark::Chips {
                    at: c,
                    age,
                    n: 6,
                    reach: 34.0,
                    seed: seed(tc),
                    col: [196.0, 214.0, 226.0],
                });
            }
        }
        let big = self.row[N - 1].big;
        let (at, way) = self.stands(N - 1, b);
        if let Some((tc, hit)) = self.crash
            && t >= tc
        {
            let age = t - tc;
            let w = dir(way);
            let side = cross(UP, w);
            for i in 0..8 {
                let s = if i % 2 == 0 { 1.0 } else { -1.0 };
                let far = TALL * big * (0.2 + 0.27 * f64::from(i / 2));
                out.marks.push(Mark::Dust {
                    at: add(add(world(at, 0.0), mul(w, far)), mul(side, s * 0.55 * big)),
                    u: (age / 0.55).min(1.0),
                    r: 34.0,
                    seed: seed(tc) + i as u64,
                });
            }
            let mid = add(world(at, 0.2), mul(w, TALL * big * 0.55));
            if age < 0.17 {
                out.marks.push(Mark::Star {
                    at: mid,
                    r: if hit > 0 { 104.0 } else { 78.0 },
                    u: age / 0.17,
                    turn: 0.2,
                });
            }
            out.marks.push(Mark::Chips {
                at: mid,
                age,
                n: 16,
                reach: 90.0,
                seed: seed(tc) + 3,
                col: [214.0, 226.0, 236.0],
            });
        }
    }

    /// Where the biggest will come down: its shadow, and a dashed line round it.
    pub fn overlay(&self, arr: &mut Img<f32>, cam: &Cam, t: f64) {
        let b = self.b(t);
        if t >= self.t_end || !(LOCK + 0.05..CRASH).contains(&b) || self.lean.is_none() {
            return;
        }
        let u = part(LOCK + 0.05, CRASH, b);
        let (at, way) = self.lean.expect("it leans");
        let c = self.row[N - 1];
        let side = [-way[1], way[0]];
        let half = 0.5 * c.big;
        let p = |s: f64, x: f64| [at[0] + way[0] * s + side[0] * x, at[1] + way[1] * s + side[1] * x];
        let long = TALL * c.big * (0.45 + 0.55 * ss(0.0, 0.5, u));
        paint::floor_poly(
            arr,
            cam,
            &[p(0.0, -half), p(long, -half), p(long, half), p(0.0, half)],
            [16.0, 10.0, 26.0],
            0.5,
        );
        for (a, z) in [
            (p(0.0, -half), p(long, -half)),
            (p(long, -half), p(long, half)),
            (p(long, half), p(0.0, half)),
        ] {
            let n = (super::dist(a, z) / 0.36).ceil().max(1.0) as i32;
            for i in 0..n {
                let q = |v: f64| mix2(a, z, v / f64::from(n));
                paint::floor_line(arr, cam, q(f64::from(i)), q(f64::from(i) + 0.55), 0.09, PAPER, 1.0);
            }
        }
    }

    pub fn foe(&self, p: &PictureCtx, k: usize, t: f64) -> Option<Hold> {
        if t < self.t0 || t >= self.t_end {
            return None;
        }
        let flat = |from: f64, len: f64, k: f64| {
            let q = 1.0 - part(from, from + len, t);
            Hold::up(0.0).shaped(1.0 + k * q * q, 1.0 - k * q * q)
        };
        if let Some((tc, hit)) = self.crash
            && hit > 0
            && t >= tc
            && t < tc + PIN + FREE
        {
            if hit < 2 {
                return Some(flat(tc, 0.3, 0.5));
            }
            // squashed under it, and out like a pip
            let u = part(tc + PIN, tc + PIN + FREE, t);
            let q = (1.0 - u) * (1.0 - u);
            let mut hold = Hold::up(0.0).shaped(1.0 + 0.55 * q, 1.0 - 0.52 * q);
            hold.at = Some(mix2(super::spot(p, 1 - k, tc), super::spot(p, 1 - k, t), u * u));
            return Some(hold);
        }
        self.clips
            .iter()
            .rev()
            .find(|c| t >= c.0 && t < c.0 + 0.14)
            .map(|c| flat(c.0, 0.14, 0.22))
    }

    pub fn me(&self, p: &PictureCtx, k: usize, t: f64) -> Option<Hold> {
        if t < self.t0 || t >= self.t_end {
            return None;
        }
        let b = self.b(t);
        let top = 2.12 * self.row[0].big;
        // only when it did get up there
        let there = super::dist(super::spot(p, k, self.t0 + 1.75 * self.beat), self.row[0].at) < 0.2;
        if !there {
            return None;
        }
        if (0.5..SIT).contains(&b) {
            let u = part(0.5, SIT, b);
            return Some(Hold::up(top * ss(0.3, 1.0, u) + 1.1 * arc(u)));
        }
        if (SIT..TIP[0]).contains(&b) {
            let q = 1.0 - part(SIT, SIT + 0.25, b);
            return Some(Hold::up(top - 0.05 * q).shaped(1.0 + 0.14 * q, 1.0 - 0.16 * q));
        }
        // over it goes, with the chair
        let u = part(TIP[0], TIP[0] + 0.45, b);
        (b >= TIP[0] && u < 1.0).then(|| Hold::up(top * (1.0 - u * u) + 0.25 * arc(u)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// They fall, lie there a moment, get up one by one in the order they fell, and are under the floor in time, also
    /// when it is broken off early.
    #[test]
    fn the_chairs_leave_one_by_one() {
        let row = [Chair {
            at: [1.0, 0.0],
            way: [0.0, 1.0],
            big: 1.0,
        }; N];
        let mut s = Show {
            t0: 0.0,
            t_end: 8.0,
            beat: 1.0,
            row,
            lean: None,
            crash: None,
            clips: Vec::new(),
            leaves: LEAVES,
        };
        for leaves in [LEAVES, 4.2] {
            s.leaves = leaves;
            assert!((1..N).all(|i| s.leave(i) > s.leave(i - 1)));
            for i in 0..N {
                let off = s.leave(i);
                let top = |b: f64| s.pose(i, b).of([0.0, TALL, 0.0])[1];
                assert!(top(off + RISE) > 1.9, "chair {i} is up again: {}", top(off + RISE));
                assert!(
                    top(off + RISE + SINK) < 0.05,
                    "chair {i} is gone: {}",
                    top(off + RISE + SINK)
                );
            }
            assert!(s.t_gone() >= s.leave(N - 1) + RISE + SINK - 1e-9);
        }
    }
}
