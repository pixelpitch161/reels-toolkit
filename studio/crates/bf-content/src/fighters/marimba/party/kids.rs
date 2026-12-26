//! The children: from everywhere, over all four ropes, in both fighters' colours, and away again with their arms full. How
//! one of them comes over the ropes, runs, scuffles and goes, for EVERYBODY'S TURN and for the end alike.

use bf_core::dmath::{self, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::AP;

use super::act::Scene;
use super::can::{Paper, tones};
use super::gear::hop;
use super::kit::{P2, W2, deep, lerp, lerp2, px, rnd, ss};
use super::marks;
use super::props::PAPERS;
use super::sprites::{KIDS, Lay, ink, kid_inks, sprite};

/// How far from the ring's middle they stand on its edge, and where they land when they have come over the ropes.
const EDGE: f64 = AP + 0.22;
const LAND: f64 = 2.35;
/// How deep they are before one sees them, and how high they leap over the ropes (ring units).
const DEEP: f64 = 1.7;
const LEAP: f64 = 1.75;

/// The spot `a` along side `side` of the ring, `out` from its middle: 0 the upper left side, 1 the upper right, 2 the lower
/// right, 3 the lower left.
pub(super) fn rim(side: usize, a: f64, out: f64) -> W2 {
    match side % 4 {
        0 => [-out, a],
        1 => [a, -out],
        2 => [out, a],
        _ => [a, out],
    }
}

/// One child at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Kid {
    /// Which of them: its hair, its hat and its shirt go by it.
    pub(super) who: usize,
    pub(super) at: W2,
    pub(super) h: f64,
    /// Its picture, without `child_`.
    pub(super) name: &'static str,
    pub(super) left: bool,
    pub(super) k: P2,
    pub(super) th: f64,
    /// It stands behind this side's edge: nothing of it is seen below that.
    pub(super) behind: Option<usize>,
    /// How much nearer than it is it is painted: it is on top of what lies there.
    pub(super) near: f64,
}

/// Which of the two pictures of a run it is.
fn step(who: usize, t: f64) -> &'static str {
    if (t * 11.0 + 0.37 * who as f64).rem_euclid(2.0) < 1.0 {
        "run0"
    } else {
        "run1"
    }
}

/// Whether the way from `a` to `b` goes to the left on the picture.
pub(super) fn leftward(a: W2, b: W2) -> bool {
    (b[0] - b[1]) - (a[0] - a[1]) < 0.0
}

impl Kid {
    /// It stands still.
    pub(super) fn stands(who: usize, at: W2, name: &'static str, left: bool) -> Kid {
        Kid {
            who,
            at,
            h: 0.0,
            name,
            left,
            k: (1.0, 1.0),
            th: 0.0,
            behind: None,
            near: 0.0,
        }
    }

    /// It comes over side `side` at `a`: up behind the edge first, a look over the ropes, and the leap (`u` 0 to 1).
    pub(super) fn comes(who: usize, side: usize, a: f64, u: f64) -> Kid {
        let up = ss(0.0, 0.3, u);
        let v = ((u - 0.45) / 0.55).clamp(0.0, 1.0);
        let left = leftward(rim(side, a, EDGE), [0.0; 2]);
        Kid {
            h: -DEEP * (1.0 - up) + LEAP * hop(v),
            k: (
                1.0 - 0.08 * hop(v),
                1.0 + 0.1 * hop(v) - 0.12 * ss(0.34, 0.45, u) * (1.0 - ss(0.45, 0.5, u)),
            ),
            behind: (v <= 0.0 && side % 4 < 2).then_some(side % 4),
            ..Kid::stands(who, rim(side, a, lerp(EDGE, LAND, v)), "up", left)
        }
    }

    /// It goes out over side `side` at `a`, its arms full: the leap, and down behind the edge.
    pub(super) fn goes(who: usize, side: usize, a: f64, u: f64) -> Kid {
        let v = (u / 0.6).clamp(0.0, 1.0);
        let down = ((u - 0.6) / 0.4).clamp(0.0, 1.0);
        let left = leftward([0.0; 2], rim(side, a, EDGE));
        Kid {
            h: LEAP * hop(v) - DEEP * down * down,
            behind: (v >= 1.0 && side % 4 < 2).then_some(side % 4),
            ..Kid::stands(who, rim(side, a, lerp(LAND, EDGE, v)), "carry", left)
        }
    }

    /// It runs from `a` to `b`.
    pub(super) fn runs(who: usize, a: W2, b: W2, u: f64, t: f64, carries: bool) -> Kid {
        let left = leftward(a, b);
        let bob = (t * 11.0 + 0.37 * who as f64).rem_euclid(1.0);
        Kid {
            h: 0.16 * hop(bob),
            th: if left { -0.1 } else { 0.1 },
            ..Kid::stands(who, lerp2(a, b, u), if carries { "carry" } else { step(who, t) }, left)
        }
    }

    /// It scuffles for sweets round `at`: dives, comes up with its arms in the air, dives again.
    pub(super) fn scuffles(who: usize, at: W2, reach: f64, t: f64) -> Kid {
        let every = 0.2 + 0.05 * rnd(700 + who as u64, 1);
        let v = t / every + rnd(700 + who as u64, 2);
        let (n, u) = (v.floor(), v.fract());
        let spot = |n: f64| {
            let sd = 731 * who as u64 + (n.rem_euclid(997.0)) as u64;
            let a = TAU * rnd(sd, 3);
            let r = reach * rnd(sd, 4).sqrt();
            // (they are all round it, but more of them beside it than before it)
            let (x, y) = (1.35 * r * dmath::cos(a), 0.8 * r * dmath::sin(a));
            [
                at[0] + (x + y) * std::f64::consts::FRAC_1_SQRT_2,
                at[1] + (y - x) * std::f64::consts::FRAC_1_SQRT_2,
            ]
        };
        let (a, b) = (spot(n), spot(n + 1.0));
        let dives = (n as i64 + who as i64).rem_euclid(2) == 0;
        Kid {
            h: 0.55 * hop(u),
            k: if u < 0.12 { (1.12, 0.86) } else { (1.0, 1.0) },
            ..Kid::stands(
                who,
                lerp2(a, b, ss(0.0, 1.0, u)),
                if dives { "dive" } else { "up" },
                leftward(a, b),
            )
        }
    }

    /// How deep it lies, as the painter sorts.
    pub(super) fn deep(&self, cam: &Cam) -> f64 {
        deep(cam, self.at, self.h.max(0.0) + 0.3) - self.near
    }

    /// Whether it is outside the two upper ropes: those are drawn over it.
    pub(super) fn outside(&self) -> bool {
        self.at[0] < -3.3 || self.at[1] < -3.3
    }

    pub(super) fn draw(&self, p: &PictureCtx, cam: &Cam, on: &mut dyn Paper) {
        let c = px(cam, self.at, self.h);
        if self.k.0 < 0.05 {
            return;
        }
        let mut colours = kid_inks(self.who / 2 % KIDS, p.col[self.who % 2]);
        if self.name == "carry" {
            // (what it carries off is not the same for all)
            let col = PAPERS[self.who / 3 % PAPERS.len()];
            for (letter, tone) in [(b'p', col), (b'f', tones(col).0), (b'P', tones(col).1)] {
                colours[usize::from(letter)] = ink(tone);
            }
        }
        let edge = self.behind.map(|s| {
            let (a, b) = (rim(s, -AP, AP), rim(s, AP, AP));
            (px(cam, a, 0.0), px(cam, b, 0.0))
        });
        sprite(&format!("child_{}", self.name)).draw(
            &mut Over { on, edge },
            c,
            &Lay {
                left: self.left,
                k: self.k,
                th: self.th,
                inks: Some(&colours),
                ..Lay::default()
            },
        );
    }

    /// Its shadow, if it is over the canvas.
    pub(super) fn shade(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        if self.h >= 0.0 && self.at.iter().all(|v| v.abs() < AP) {
            marks::shade(
                on,
                s.cam(),
                self.at,
                0.25 * self.k.0.min(1.0) * (1.0 - 0.25 * self.h.min(2.0)),
                0.34,
            );
        }
    }
}

/// Draws only what is over a line across the picture.
struct Over<'a> {
    on: &'a mut dyn Paper,
    edge: Option<(P2, P2)>,
}

impl Paper for Over<'_> {
    fn put(&mut self, x: i64, y: i64, col: V3, a: f64) {
        if let Some((p, q)) = self.edge {
            let u = (x as f64 + 0.5 - p.0) / (q.0 - p.0);
            if y as f64 + 0.5 > lerp(p.1, q.1, u) {
                return;
            }
        }
        self.on.put(x, y, col, a);
    }
}

/// One child's way through the ring in the stampede.
#[derive(Clone, Copy, Debug)]
pub(super) struct Run {
    who: usize,
    /// From where, and out where: the side, and how far along it.
    from: (usize, f64),
    to: (usize, f64),
    /// It is seen, it is there, it goes, it is at the ropes.
    comes: f64,
    there: f64,
    leaves: f64,
    out: f64,
    /// It runs to the second place there is, not to the first.
    second: bool,
}

/// How many they are.
pub(super) const MANY: usize = 40;
/// How far round what they are after they scuffle for it.
const ROUND: f64 = 1.35;
/// Seconds the leap out of the ring takes.
const OUT: f64 = 0.34;

/// All of them: they come from `t` on, the first are there at `first`, the last are at the ropes at `bare`.
pub(super) fn stampede(t: f64, first: f64, bare: f64) -> Vec<Run> {
    let long = (bare - first).max(0.3);
    (0..MANY)
        .map(|i| {
            let sd = 900 + 13 * i as u64;
            let late = ((i * 17) % MANY) as f64 / MANY as f64;
            let there = first + 0.42 * long * late;
            let leaves = (first + long * lerp(0.36, 0.76, rnd(sd, 1))).max(there + 0.1);
            let side = i % 4;
            // (most of them run right across the ring)
            let to = if rnd(sd, 2) < 0.7 { side + 2 } else { side + 1 } % 4;
            Run {
                who: i,
                from: (side, 5.0 * (rnd(sd, 3) - 0.5)),
                to: (to, 5.0 * (rnd(sd, 4) - 0.5)),
                comes: t + 0.36 * long * late,
                there,
                leaves,
                out: leaves + 0.24 * long,
                second: i % 8 > 3,
            }
        })
        .collect()
}

impl Run {
    /// Where it is at `t`: what they are after lies at `goal`, and what else at `other`.
    pub(super) fn at(&self, t: f64, goal: W2, other: W2) -> Option<Kid> {
        let to = if self.second { other } else { goal };
        if t < self.comes || t > self.out + OUT {
            return None;
        }
        let over = lerp(self.comes, self.there, 0.7);
        Some(if t < over {
            Kid::comes(
                self.who,
                self.from.0,
                self.from.1,
                (t - self.comes) / (over - self.comes),
            )
        } else if t < self.there {
            let u = (t - over) / (self.there - over);
            let there = Kid::scuffles(self.who, to, ROUND, self.there).at;
            Kid::runs(self.who, rim(self.from.0, self.from.1, LAND), there, u, t, false)
        } else if t < self.leaves {
            Kid::scuffles(self.who, to, ROUND, t)
        } else if t < self.out {
            let was = Kid::scuffles(self.who, to, ROUND, self.leaves);
            let u = (t - self.leaves) / (self.out - self.leaves);
            Kid::runs(self.who, was.at, rim(self.to.0, self.to.1, LAND), u, t, true)
        } else {
            Kid::goes(self.who, self.to.0, self.to.1, (t - self.out) / OUT)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everybody comes, nobody stays, and nobody jumps from one place to another.
    #[test]
    fn forty_come_and_forty_go() {
        let all = stampede(10.0, 10.32, 11.18);
        assert_eq!(all.len(), MANY);
        let goal = [1.0, -1.0];
        let seen = |t: f64| all.iter().filter(|r| r.at(t, goal, goal).is_some()).count();
        assert_eq!((seen(9.99), seen(12.2)), (0, 0));
        assert!(seen(10.75) > 34, "{}", seen(10.75));
        for r in &all {
            let mut was: Option<Kid> = None;
            for i in 0..200 {
                let now = r.at(10.0 + 0.01 * f64::from(i), goal, goal);
                if let (Some(a), Some(b)) = (was, now) {
                    let d = dmath::hypot(a.at[0] - b.at[0], a.at[1] - b.at[1]);
                    assert!(d < 0.75, "{} at {i}: {d}", r.who);
                }
                was = now;
            }
        }
    }
}
