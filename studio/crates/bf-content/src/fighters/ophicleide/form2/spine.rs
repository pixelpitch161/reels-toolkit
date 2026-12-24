//! How the snake lies: the line of its body as a row of points from the rim of its ball to the joint of its neck, in the still
//! picture's pixels. A shape is worked out from where its ball is and where its head has to be; [`Spine::follow`] lets the body come
//! after its head, a little late in the middle, as a rope would.
//!
//! A point is `[x, y, z]`: its place on the floor of the ring as the picture shows it, and how high over that it is (drawn at
//! `y - z`).

use bf_core::dmath::{self as dm, PI, TAU};

/// A point of the body: its place on the floor on the picture, its height (pixels).
pub(super) type V = [f64; 3];
/// A place on the picture.
pub(super) type P2 = (f64, f64);

/// How many points a body has.
pub(super) const N: usize = 30;
/// The rim of the glass, where its tail holds it (pixels from the middle).
const RIM: f64 = 26.0;
/// How far from the ball the body lies when it is coiled round it, and how much flatter that ring is on the picture.
const ROUND: f64 = 42.0;
const FLAT: f64 = 0.72;

/// 0 before `a`, 1 after `b`, smooth between.
pub(super) fn go(u: f64, a: f64, b: f64) -> f64 {
    let v = ((u - a) / (b - a)).clamp(0.0, 1.0);
    v * v * (3.0 - 2.0 * v)
}

pub(super) fn lerp(a: P2, b: P2, u: f64) -> P2 {
    (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
}

fn mix(a: V, b: V, u: f64) -> V {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * u)
}

/// Where a point is seen.
pub(super) fn seen(v: V) -> P2 {
    (v[0], v[1] - v[2])
}

pub(super) fn apart(a: P2, b: P2) -> f64 {
    dm::hypot(a.0 - b.0, a.1 - b.1)
}

/// The direction from `a` to `b`, and how far that is.
pub(super) fn way(a: P2, b: P2) -> (P2, f64) {
    let d = apart(a, b);
    if d < 1e-6 {
        ((1.0, 0.0), 0.0)
    } else {
        (((b.0 - a.0) / d, (b.1 - a.1) / d), d)
    }
}

/// A ball as the still picture shows it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Ball {
    /// The place on the floor it stands on.
    pub x: f64,
    pub y: f64,
    /// How high its middle is over that.
    pub up: f64,
    /// How big it is drawn (1: 21.6 px of glass).
    pub s: f64,
}

impl Ball {
    pub fn mid(&self) -> P2 {
        (self.x, self.y - self.up)
    }

    /// A place seen `x`, `y` from its middle that belongs to the row of the floor it stands on.
    pub fn over(&self, x: f64, y: f64) -> V {
        [self.x + x, self.y - 2.0, self.up - 2.0 - y]
    }
}

/// How long a line is on the picture.
pub(super) fn long(p: &[V]) -> f64 {
    p.windows(2).map(|w| apart(seen(w[0]), seen(w[1]))).sum()
}

/// `n` points along the line `p`, equally far apart as they are seen.
pub(super) fn even(p: &[V], n: usize) -> Vec<V> {
    let all = long(p);
    if p.len() < 2 || all < 1e-6 {
        return vec![p.first().copied().unwrap_or_default(); n];
    }
    let step = all / (n - 1) as f64;
    let mut out = Vec::with_capacity(n);
    let mut arc = 0.0;
    for w in p.windows(2) {
        let d = apart(seen(w[0]), seen(w[1]));
        while d > 0.0 && out.len() < n && out.len() as f64 * step <= arc + d + 1e-9 {
            out.push(mix(w[0], w[1], ((out.len() as f64 * step - arc) / d).clamp(0.0, 1.0)));
        }
        arc += d;
    }
    while out.len() < n {
        out.push(p[p.len() - 1]);
    }
    out
}

/// A smooth line through the points `c`.
pub(super) fn round(c: &[V]) -> Vec<V> {
    const STEPS: usize = 10;
    if c.len() < 3 {
        return c.to_vec();
    }
    let at = |i: i64| c[i.clamp(0, c.len() as i64 - 1) as usize];
    let mut out = Vec::with_capacity(c.len() * STEPS);
    for i in 0..c.len() as i64 - 1 {
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for j in 0..STEPS {
            let u = j as f64 / STEPS as f64;
            let (u2, u3) = (u * u, u * u * u);
            out.push([0, 1, 2].map(|k| {
                0.5 * (2.0 * p1[k]
                    + (p2[k] - p0[k]) * u
                    + (2.0 * p0[k] - 5.0 * p1[k] + 4.0 * p2[k] - p3[k]) * u2
                    + (3.0 * p1[k] - p0[k] - 3.0 * p2[k] + p3[k]) * u3)
            }));
        }
    }
    out.push(c[c.len() - 1]);
    out
}

fn bezier(a: V, b: V, c: V, d: V) -> Vec<V> {
    (0..=16)
        .map(|i| {
            let u = f64::from(i) / 16.0;
            let (ab, bc, cd) = (mix(a, b, u), mix(b, c, u), mix(c, d, u));
            mix(mix(ab, bc, u), mix(bc, cd, u), u)
        })
        .collect()
}

/// A place seen `d` px behind the joint `j`, in the direction the neck comes from.
fn nape(j: V, neck: P2, d: f64) -> V {
    [j[0] + neck.0 * d, j[1], j[2] - neck.1 * d]
}

/// Coiled round its ball, `total` px of it: from the rim, round the front, and up behind the ball on one side (`turn` 1: up on its
/// left, to look to the right; -1 the other way round) to the joint `j`, which it reaches from the direction `neck`.
pub(super) fn coiled(b: &Ball, j: V, neck: P2, total: f64, turn: f64) -> Vec<V> {
    let foot = [b.x - turn * ROUND * b.s, b.y - 1.0, 0.0];
    let tall = (foot[1] - (j[1] - j[2])).max(20.0);
    let mut c1 = [foot[0] - turn * 6.0, foot[1] - 8.0, 0.55 * tall];
    let end = nape(j, neck, 12.0);
    let mut c2 = nape(j, neck, 12.0 + 0.42 * apart(seen(foot), seen(end)).min(90.0));
    // on its way to the other side of the ball it goes over it, not across its face
    let mid = b.mid();
    let over = go((j[0] - b.x) * turn, -20.0, 26.0) * go(seen(j).1 - mid.1, -70.0, -30.0);
    if over > 0.0 {
        let lift = |q: &mut V, y: f64| q[2] += over * (seen(*q).1 - (mid.1 - y)).max(0.0);
        lift(&mut c1, 84.0);
        lift(&mut c2, 66.0);
    }
    let mut up = bezier(foot, c1, c2, end);
    up.push(j);
    let left = (total - long(&up)).max(30.0);
    let mut out = ring(b, left, turn);
    out.extend(up);
    out
}

/// Coiled round its ball and up on the side `turn` says, through the places `c` (seen from the middle of the ball) to its head.
pub(super) fn risen(b: &Ball, c: &[P2], total: f64, turn: f64) -> Vec<V> {
    let mut up = vec![[b.x - turn * ROUND * b.s, b.y - 1.0, 0.0]];
    up.extend(c.iter().map(|&(x, y)| {
        let z = (b.up - y).max(0.0);
        [b.x + x, b.y - b.up + y + z, z]
    }));
    let up = round(&up);
    let mut out = ring(b, (total - long(&up)).max(30.0), turn);
    out.extend(up);
    out
}

/// `left` px of body round the ball, from the rim to the place where the neck goes up.
pub(super) fn ring(b: &Ball, left: f64, turn: f64) -> Vec<V> {
    let (rx, ry) = (ROUND * b.s, ROUND * FLAT * b.s);
    let sweep = left / (0.87 * rx);
    let n = (sweep / 0.25).ceil().max(3.0) as usize;
    let mid = b.mid();
    (0..n)
        .map(|i| {
            let u = i as f64 / n as f64;
            let gone = sweep * u;
            let a = PI - (sweep - gone);
            // (each turn lies outside the one before it)
            let wide = 1.0 - 0.16 * (sweep - gone - TAU).max(0.0) / PI;
            let (c, s) = (turn * dm::cos(a), dm::sin(a));
            let lies = [b.x + c * rx * wide, b.y + 2.0 + s * ry * wide, 0.0];
            let rim = (mid.0 + RIM * b.s * c, mid.1 + RIM * b.s * s);
            let out = go(gone, 0.0, 0.7_f64.min(0.5 * sweep));
            let held = [rim.0, b.y + 6.0 * s, b.y + 6.0 * s - rim.1];
            mix(held, lies, out)
        })
        .collect()
}

/// From the rim of its ball to the joint `j` in `bends` waves, as big as it takes to use up `total` px of it; `phase` runs the waves
/// along the body, `side` says to which side the first one goes.
pub(super) fn waves(b: &Ball, j: V, neck: P2, total: f64, bends: f64, phase: f64, side: f64) -> Vec<V> {
    let mid = b.mid();
    let end = nape(j, neck, 24.0);
    let (to, _) = way(mid, seen(end));
    let rim = (mid.0 + RIM * b.s * to.0, mid.1 + RIM * b.s * to.1);
    let from = [rim.0, b.y, b.y - rim.1];
    let (d, far) = way(seen(from), seen(end));
    let across = [-d.1, 0.8 * d.0];
    let line = |a: f64| -> Vec<V> {
        (0..=36)
            .map(|i| {
                let u = f64::from(i) / 36.0;
                let fat = dm::sin(PI * u).max(0.0).sqrt() * a * side * dm::sin(TAU * bends * u + phase);
                let mut q = mix(from, end, u);
                // (what is not held up lies on the floor)
                let low = go(u, 0.0, 0.2) * (1.0 - go(u, 0.75, 1.0));
                let z = q[2] * (1.0 - 0.7 * low);
                q[1] -= q[2] - z;
                q[2] = z;
                q[0] += across[0] * fat;
                q[1] += across[1] * fat;
                q
            })
            .collect()
    };
    let want = total - 24.0;
    let mut a = 0.0;
    if far < want {
        let (mut lo, mut hi) = (0.0, 58.0);
        for _ in 0..9 {
            a = 0.5 * (lo + hi);
            if long(&line(a)) < want {
                lo = a;
            } else {
                hi = a;
            }
        }
    }
    let mut out = line(a);
    out.push(nape(j, neck, 10.0));
    out.push(j);
    out
}

/// Throws the line `p` to the side by `much` px where it is `u` of the way along (0 to 1), and round that place.
pub(super) fn kicked(p: &mut [V], u: f64, much: f64) {
    let n = p.len();
    if n < 3 {
        return;
    }
    let all = long(p).max(1.0);
    let mut arc = 0.0;
    let was = p.to_vec();
    for i in 1..n - 1 {
        arc += apart(seen(was[i - 1]), seen(was[i]));
        let d = (arc / all - u) / 0.12;
        let kick = much * dm::exp(-d * d);
        let (to, _) = way(seen(was[i - 1]), seen(was[i + 1]));
        p[i][0] -= to.1 * kick;
        p[i][2] -= to.0 * kick;
        if p[i][2] < 0.0 {
            p[i][1] -= p[i][2];
            p[i][2] = 0.0;
        }
    }
}

/// Once round the ball `foe` and up, the joint at `j`.
pub(super) fn wrapped(b: &Ball, foe: &Ball, j: V, neck: P2, turn: f64) -> Vec<V> {
    let mid = b.mid();
    let (to, _) = way(mid, foe.mid());
    let rim = (mid.0 + RIM * b.s * to.0, mid.1 + RIM * b.s * to.1);
    let from = dm::atan2(b.y - foe.y, b.x - foe.x);
    let mut c = vec![[rim.0, b.y, b.y - rim.1]];
    for i in 0..=8 {
        let u = f64::from(i) / 8.0;
        let a = from + turn * TAU * u;
        c.push([
            foe.x + 38.0 * foe.s * dm::cos(a),
            foe.y + 21.0 * foe.s * dm::sin(a),
            6.0 + 26.0 * u,
        ]);
    }
    c.push(nape(j, neck, 26.0));
    c.push(nape(j, neck, 10.0));
    c.push(j);
    round(&c)
}

/// On its back beside the ball, `total` px of it; to its right (`side` 1) or left.
pub(super) fn lying(b: &Ball, total: f64, side: f64) -> Vec<V> {
    const LIES: [P2; 11] = [
        (10.0, 27.0),
        (20.0, 47.0),
        (46.0, 55.0),
        (66.0, 35.0),
        (62.0, 7.0),
        (84.0, -13.0),
        (108.0, -1.0),
        (108.0, 29.0),
        (102.0, 55.0),
        (118.0, 75.0),
        (142.0, 75.0),
    ];
    let line = |k: f64| {
        let c: Vec<V> = LIES
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| {
                let k = if i == 0 { 1.0 } else { k };
                [b.x + side * k * x, b.y - b.up + y * k.min(1.1), 0.0]
            })
            .collect();
        round(&c)
    };
    let whole = long(&line(1.0));
    line((total / whole).clamp(0.7, 1.3))
}

/// The body as it is, and how it goes on.
#[derive(Clone, Debug)]
pub(super) struct Spine {
    pub p: [V; N],
}

impl Spine {
    pub fn new(goal: &[V]) -> Spine {
        let e = even(goal, N);
        Spine {
            p: std::array::from_fn(|i| e[i]),
        }
    }

    pub fn joint(&self) -> V {
        self.p[N - 1]
    }

    /// Follows the shape `goal` for `dt` seconds: the end at the ball is there at once, the middle `late` seconds later, the head
    /// `head` seconds, and the neck goes with it.
    pub fn follow(&mut self, goal: &[V], dt: f64, late: f64, head: f64) {
        let mut e = even(goal, N);
        if head > 0.0 {
            let left = dm::exp(-dt / head);
            let off = [0, 1, 2].map(|c| (self.p[N - 1][c] - e[N - 1][c]) * left);
            for (i, q) in e.iter_mut().enumerate() {
                let w = go(i as f64 / (N - 1) as f64, 0.45, 0.95);
                (0..3).for_each(|c| q[c] += off[c] * w);
            }
        }
        for (i, (p, g)) in self.p.iter_mut().zip(e).enumerate() {
            let u = i as f64 / (N - 1) as f64;
            let slow = late * (1.0 - (2.0 * u - 1.0).abs()).min(0.5) * 2.0;
            *p = if slow < 1e-3 {
                g
            } else {
                mix(*p, g, 1.0 - dm::exp(-dt / slow))
            };
        }
    }

    /// Hangs on its ball and is dragged about: every point follows the one before it, `total` px in all, and sinks to the floor.
    pub fn dragged(&mut self, b: &Ball, total: f64, dt: f64) {
        let step = total / (N - 1) as f64;
        let mid = b.mid();
        let (to, _) = way(mid, seen(self.p[2]));
        self.p[0] = [
            mid.0 + RIM * b.s * to.0,
            b.y + 4.0 * to.1,
            b.y + 4.0 * to.1 - mid.1 - RIM * b.s * to.1,
        ];
        for i in 1..N {
            let last = self.p[i - 1];
            let mut q = self.p[i];
            q[2] = (q[2] - 260.0 * dt).max(0.0);
            // (as it is seen, so that it keeps its length)
            let (w, d) = way(seen(last), seen(q));
            if d > step {
                let to = (last[0] + w.0 * step, last[1] - last[2] + w.1 * step);
                q = [to.0, to.1 + q[2], q[2]];
            }
            self.p[i] = q;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const B: Ball = Ball {
        x: 180.0,
        y: 290.0,
        up: 19.0,
        s: 1.0,
    };

    #[test]
    fn a_coiled_snake_is_as_long_as_it_is() {
        for total in [216.0, 300.0, 360.0] {
            for turn in [-1.0, 1.0] {
                let j = B.over(20.0 * turn, -52.0);
                let p = coiled(&B, j, (-turn, 0.0), total, turn);
                assert!((long(&p) - total).abs() < 0.12 * total, "{} for {total}", long(&p));
                assert!(apart(seen(p[0]), B.mid()) < 27.0);
                assert_eq!(*p.last().unwrap(), j);
            }
        }
    }

    #[test]
    fn its_waves_use_it_up() {
        let j = [315.0, 280.0, 10.0];
        let p = waves(&B, j, (-1.0, 0.0), 216.0, 1.0, 0.0, 1.0);
        assert!((long(&p) - 216.0).abs() < 12.0, "{}", long(&p));
        // further away than it is long, it is straight
        let far = waves(&B, [340.0, 280.0, 10.0], (-1.0, 0.0), 100.0, 1.0, 0.0, 1.0);
        assert!(long(&far) < 170.0);
    }

    #[test]
    fn points_are_equally_far_apart() {
        let e = even(&[[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [10.0, 30.0, 0.0]], 5);
        assert_eq!(e[1], [10.0, 0.0, 0.0]);
        assert_eq!(e[4], [10.0, 30.0, 0.0]);
        assert_eq!(e.len(), 5);
    }
}
