//! The sand: some thousand grains, each with its own way across the plate. Where every grain goes is worked out once, before
//! the first picture ([`Sand::leg`]); where it is at any moment is a plain function of the time ([`Leg::at`]). A grain that
//! has arrived is no longer drawn by itself: it is part of a line, or of a letter, and those fill up as fast as the grains
//! come in ([`Leg::filled`]).

use bf_core::dmath::{self, PI};

use super::super::draw::{W2, rnd, ss};
use super::figure::{Figure, SIDE};

/// How many grains there are.
pub(super) const GRAINS: usize = 4400;
/// One in so many never gets to the line: it stops beside it.
const STRAY: usize = 11;

/// What the sand makes when it has arrived.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Makes {
    /// Nothing: it lies about.
    Mess,
    /// The lines of a figure.
    Lines(Figure),
    /// The verdict.
    Word,
}

/// How it travels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Way {
    /// Thrown: out of one hand (at this height), in an arc over the ring.
    Thrown(f64),
    /// It hops about for so many seconds, then runs together within so many more.
    Hops(f64, f64),
    /// Swept in, the word's first letters first, within so many seconds.
    Swept(f64),
}

/// One journey of the whole sand.
#[derive(Clone, Debug)]
pub(super) struct Leg {
    pub(super) t0: f64,
    pub(super) way: Way,
    pub(super) makes: Makes,
    from: Vec<[f32; 2]>,
    via: Vec<[f32; 2]>,
    to: Vec<[f32; 2]>,
    /// When each grain sets off, seconds after the others.
    late: Vec<f32>,
}

/// A grain at one moment: where, how high, and whether it has arrived.
#[derive(Clone, Copy, Debug)]
pub(super) struct Grain {
    pub(super) p: W2,
    pub(super) h: f64,
    pub(super) there: bool,
}

/// All its journeys, in order.
#[derive(Clone, Debug, Default)]
pub(super) struct Sand {
    pub(super) legs: Vec<Leg>,
}

fn two(p: [f32; 2]) -> W2 {
    [f64::from(p[0]), f64::from(p[1])]
}

fn thin(p: W2) -> [f32; 2] {
    [p[0] as f32, p[1] as f32]
}

/// Whether grain `i` is one that never quite gets there.
pub(super) fn stray(i: usize) -> bool {
    i.is_multiple_of(STRAY)
}

/// Somewhere on the plate, evenly: grain `i`'s place in mess number `n`.
pub(super) fn anywhere(i: usize, n: usize) -> W2 {
    // (a grid with every grain somewhere in its own cell: no heaps, no bald spots)
    let side = (GRAINS as f64).sqrt().ceil();
    let j = (i * 1597 + 977 * n) % (side as usize * side as usize);
    let (cx, cy) = ((j % side as usize) as f64, (j / side as usize) as f64);
    let s = 40_000 * (n as u64 + 1) + i as u64;
    let lim = SIDE - 0.06;
    let at = |c: f64, r: f64| -lim + 2.0 * lim * (c + r) / side;
    [at(cx, rnd(s, 1)), at(cy, rnd(s, 2))]
}

/// So many jumps along the way from `a` to `b`, the first the highest: where at `u` (0 to 1), and how high.
fn hops(a: W2, b: W2, u: f64, n: f64, high: f64) -> (W2, f64) {
    let u = u.clamp(0.0, 1.0);
    let k = (u * n).floor().min(n - 1.0);
    let w = u * n - k;
    ([a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u], {
        let top = high * (1.0 - 0.55 * k / n);
        4.0 * w * (1.0 - w) * top
    })
}

impl Sand {
    /// The next journey begins at `t0`, from wherever every grain is then; `to` says where grain `i` goes that has hopped to
    /// this place on its way. `start` is where it all comes from: the hand that throws it, or the bow.
    pub(super) fn leg(&mut self, t0: f64, way: Way, makes: Makes, start: W2, to: impl Fn(usize, W2) -> W2) {
        let n = self.legs.len();
        let from: Vec<W2> = match self.legs.last() {
            Some(l) => (0..GRAINS).map(|i| l.at(i, t0).p).collect(),
            None => vec![start; GRAINS],
        };
        let via: Vec<W2> = (0..GRAINS)
            .map(|i| match way {
                Way::Hops(..) if n == 1 => {
                    // (it lies all over the plate already: it hops on the spot, more or less)
                    let s = 90_000 + i as u64;
                    let q = anywhere(i, 0);
                    [0, 1].map(|c| (q[c] + 0.6 * (rnd(s, c as u64) - 0.5)).clamp(-SIDE + 0.06, SIDE - 0.06))
                }
                // (out of the old lines to all sides, not quite as far as anywhere)
                _ => {
                    let far = anywhere(i, n);
                    [0, 1].map(|c| from[i][c] + (far[c] - from[i][c]) * 0.55)
                }
            })
            .collect();
        let late: Vec<f32> = (0..GRAINS)
            .map(|i| {
                let s = 200_000 * (n as u64 + 1) + i as u64;
                (match way {
                    Way::Thrown(_) => 0.06 * rnd(s, 1),
                    // the note runs over the plate from the bow
                    Way::Hops(..) => 0.018 * dmath::hypot(from[i][0] - start[0], from[i][1] - start[1]) * rnd(s, 1),
                    Way::Swept(_) => 0.0,
                }) as f32
            })
            .collect();
        let to: Vec<[f32; 2]> = (0..GRAINS).map(|i| thin(to(i, via[i]))).collect();
        self.legs.push(Leg {
            t0,
            way,
            makes,
            from: from.into_iter().map(thin).collect(),
            via: via.into_iter().map(thin).collect(),
            to,
            late,
        });
    }

    /// The journey the sand is on at `t`, and the one before it.
    pub(super) fn now(&self, t: f64) -> Option<(&Leg, Option<&Leg>)> {
        let i = self.legs.partition_point(|l| l.t0 <= t).checked_sub(1)?;
        Some((&self.legs[i], i.checked_sub(1).map(|j| &self.legs[j])))
    }
}

impl Leg {
    /// Grain `i` at `t`.
    pub(super) fn at(&self, i: usize, t: f64) -> Grain {
        let (a, v, b) = (two(self.from[i]), two(self.via[i]), two(self.to[i]));
        let age = t - self.t0 - f64::from(self.late[i]);
        if age <= 0.0 {
            return Grain {
                p: a,
                h: 0.0,
                there: false,
            };
        }
        let done = Grain {
            p: b,
            h: 0.0,
            there: true,
        };
        let s = i as u64;
        match self.way {
            Way::Thrown(h0) => {
                let life = 0.13 + 0.021 * dmath::hypot(b[0] - a[0], b[1] - a[1]) + 0.04 * rnd(s, 7);
                let u = age / life;
                if u >= 1.0 {
                    // it bounces once where it falls
                    let w = (age - life) / 0.07;
                    return if w >= 1.0 {
                        done
                    } else {
                        Grain {
                            p: b,
                            h: 0.4 * w * (1.0 - w) * (0.4 + rnd(s, 8)),
                            there: false,
                        }
                    };
                }
                let p = [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u];
                let h = h0 * (1.0 - u) + 4.0 * u * (1.0 - u) * (0.55 + 0.5 * rnd(s, 9));
                Grain { p, h, there: false }
            }
            Way::Hops(mess, run) => {
                let m = mess * (0.86 + 0.28 * rnd(s, 3));
                if age < m {
                    let n = 2.0 + f64::from(u8::from(rnd(s, 4) > 0.45));
                    let (p, h) = hops(a, v, age / m, n, 0.2 + 0.34 * rnd(s, 5));
                    return Grain { p, h, there: false };
                }
                let r = run * (0.55 + 0.45 * rnd(s, 6));
                let u = (age - m) / r;
                if u >= 1.0 {
                    return done;
                }
                // two jumps, and it slides the last of the way
                let e = 1.0 - (1.0 - u) * (1.0 - u);
                let (p, h) = hops(v, b, e, 3.0, 0.1 + 0.14 * rnd(s, 8));
                Grain {
                    p,
                    h: if e > 0.67 { 0.0 } else { h },
                    there: false,
                }
            }
            Way::Swept(all) => {
                let first = f64::from(self.via[i][0]);
                let wait = 0.52 * all * first + 0.06 * all * rnd(s, 3);
                let r = 0.4 * all;
                let u = ((age - wait) / r).max(0.0);
                if u >= 1.0 {
                    return done;
                }
                let e = u * u * (3.0 - 2.0 * u);
                let bend = 0.5 * dmath::sin(PI * e) * (rnd(s, 5) - 0.5);
                let (p, h) = hops(a, b, e, 4.0, 0.12 + 0.2 * rnd(s, 8));
                let d = [b[0] - a[0], b[1] - a[1]];
                Grain {
                    p: [p[0] - d[1] * bend, p[1] + d[0] * bend],
                    h: if u > 0.0 { h } else { 0.0 },
                    there: false,
                }
            }
        }
    }

    /// For a sweep: every grain's turn, 0 the first to 1 the last (it has no stop on its way that needs the room).
    pub(super) fn take_turns(&mut self, turn: impl Fn(usize) -> f64) {
        for (i, v) in self.via.iter_mut().enumerate() {
            v[0] = turn(i) as f32;
        }
    }

    /// How much of what it makes lies there at `t` (0 to 1).
    pub(super) fn filled(&self, t: f64) -> f64 {
        let age = t - self.t0;
        match self.way {
            Way::Hops(m, r) => ss(m + 0.3 * r, m + 0.98 * r, age),
            Way::Swept(all) => (age / all).clamp(0.0, 1.0),
            Way::Thrown(_) => 0.0,
        }
    }

    /// How much of what it was before still lies there: the sand jumps out of it all at once, the nearest to the bow first.
    pub(super) fn left(&self, t: f64) -> f64 {
        1.0 - ss(0.0, 0.07, t - self.t0 - 0.02)
    }

    /// How far along the word the metal is swept clean at `t` (0 to 1).
    pub(super) fn lane(&self, t: f64) -> f64 {
        let Way::Swept(all) = self.way else {
            return 1.0;
        };
        ss(0.08 * all, 0.72 * all, t - self.t0)
    }

    /// The sweep's letter that is `u` along the word (0 to 1): how much of it has come at `t`.
    pub(super) fn letter(&self, u: f64, t: f64) -> f64 {
        let Way::Swept(all) = self.way else {
            return 1.0;
        };
        let at = 0.52 * all * u + 0.3 * all;
        ss(at, at + 0.17 * all, t - self.t0)
    }
}
