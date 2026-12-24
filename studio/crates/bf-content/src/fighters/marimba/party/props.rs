//! The party's things that are drawn by a rule, because they are seen at any angle: the paper cones, the mallet, the
//! bandana, the crescent behind a blow and the spiky star where it lands. Angles are radians on the picture: 0 to the right,
//! down is plus.
//!
//! Whoever holds turquoise has the turn: only the mallet's head and its crescent are of that colour.

use bf_core::dmath::{self, PI, TAU};

use super::can::{Can, PLAIN, Shade, step, tones, tri};
use super::kit::P2;

/// The five colours of the cones, in the order they grow.
pub(super) const PAPERS: [u8; 5] = *b"pogby";

/// A paper cone that stands on a ball.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cone {
    /// The ball's middle, and how far from it the cone's foot is.
    pub(super) at: P2,
    pub(super) foot: f64,
    pub(super) th: f64,
    pub(super) col: u8,
    /// How long it is, and half its width at the foot.
    pub(super) long: f64,
    pub(super) half: f64,
    /// How the ball is squashed; the cone goes with it.
    pub(super) k: P2,
    /// How much of its tassel is out (0 to 1), and how far the tassel hangs to a side.
    pub(super) tassel: f64,
    pub(super) sway: f64,
    /// Pixels a row of paper is high.
    pub(super) row: f64,
}

impl Cone {
    /// A whole one on a ball at `at`.
    pub(super) fn new(at: P2, th: f64, col: u8) -> Cone {
        Cone {
            at,
            foot: 26.0,
            th,
            col,
            long: 27.0,
            half: 11.0,
            k: (1.0, 1.0),
            tassel: 1.0,
            sway: 0.0,
            row: 5.0,
        }
    }

    /// `k` times as big, its foot where it was.
    pub(super) fn sized(self, k: f64) -> Cone {
        Cone {
            long: self.long * k,
            half: self.half * k.min(1.0).sqrt(),
            ..self
        }
    }

    /// Its tip on the picture.
    #[allow(dead_code)] // for the turns to come
    pub(super) fn tip(&self) -> P2 {
        let r = self.foot + self.long;
        (
            self.at.0 + dmath::cos(self.th) * r * self.k.0,
            self.at.1 + dmath::sin(self.th) * r * self.k.1,
        )
    }

    /// Draws it (before the ball: its foot lies under that).
    pub(super) fn draw(&self, s: &mut Can) {
        if self.long < 1.0 {
            return;
        }
        let (c, (sx, sy)) = (self.at, (self.k.0.max(0.1), self.k.1.max(0.1)));
        let (ux, uy) = (dmath::cos(self.th), dmath::sin(self.th));
        let (vx, vy) = (-uy, ux);
        let (l, d) = tones(self.col);
        // which flank sees the light
        let lit = if vx * -0.55 + vy * -0.83 > 0.0 { 1.0 } else { -1.0 };
        if self.tassel > 0.05 {
            // the tassel lies under the tip
            let rest: Vec<u8> = b"pybog".iter().copied().filter(|&k| k != self.col).collect();
            let r = self.foot + self.long;
            for i in 0..5usize {
                let f = i as f64 - 2.0;
                let out = (10.0 - f.abs() * 1.6) * self.tassel;
                let side = f * 2.7 * self.tassel + self.sway;
                let a = (c.0 + ux * (r - 3.0) * sx, c.1 + uy * (r - 3.0) * sy);
                let b = (
                    c.0 + (ux * (r + out) + vx * side) * sx,
                    c.1 + (uy * (r + out) + vy * side) * sy,
                );
                let m = s.cap(a, b, 1.9);
                s.fill(&m, rest[i % 4]);
            }
        }
        let place = |x: f64, y: f64| {
            let (x, y) = ((x - c.0) / sx, (y - c.1) / sy);
            (x * ux + y * uy - self.foot, x * vx + y * vy)
        };
        let wide = |t: f64| self.half * (1.0 - t / self.long * 0.94);
        let m = s.mask(|x, y| {
            let (t, q) = place(x, y);
            t >= 0.0 && t <= self.long && q.abs() <= wide(t)
        });
        s.over_ink(&m);
        for (x, y, i) in s.spots() {
            if !m[i] {
                continue;
            }
            let (t, q) = place(x, y);
            // the cut fringe: a small zigzag at the end of each row
            let odd = ((t + 1.6 * tri(q / 4.0)) / self.row).floor() as i64 % 2 != 0;
            let dark = q * lit < -wide(t) * 0.30;
            s.set(
                i,
                match (odd, dark) {
                    (true, false) => l,
                    (false, true) => d,
                    _ => self.col,
                },
            );
        }
    }
}

/// The mallet: a birch stick wound with party paper, and a head of matte turquoise wool.
#[derive(Clone, Copy, Debug)]
pub(super) struct Mallet {
    /// The end of the stick that is held, and the middle of the head.
    pub(super) hand: P2,
    pub(super) head: P2,
    /// Half the head's width across the stick.
    pub(super) r: f64,
    /// How wide it is pressed (1: not at all; 1.08 on a blow).
    pub(super) flat: f64,
    /// How thick the stick is, and how much of it is wound with paper.
    pub(super) stick: f64,
    pub(super) grip: f64,
    /// How many pixels its middle is bent out of the straight line, to the right of the way to the head.
    pub(super) bow: f64,
}

impl Mallet {
    pub(super) fn new(hand: P2, head: P2, r: f64) -> Mallet {
        Mallet {
            hand,
            head,
            r,
            flat: 1.0,
            stick: 6.0,
            grip: 0.52,
            bow: 0.0,
        }
    }

    /// A paper it fits on.
    pub(super) fn paper(&self) -> Can {
        Can::over(&[self.hand, self.head], 1.35 * self.r + 6.0 + self.bow.abs())
    }

    pub(super) fn draw(&self, s: &mut Can) {
        let (dx, dy) = (self.head.0 - self.hand.0, self.head.1 - self.hand.1);
        let n = dmath::hypot(dx, dy).max(1.0);
        let (ux, uy) = (dx / n, dy / n);
        let w = self.stick;
        let place = |x: f64, y: f64| {
            let (x, y) = (x - self.hand.0, y - self.hand.1);
            let t = x * ux + y * uy;
            let v = (t / n).clamp(0.0, 1.0);
            (t, -x * uy + y * ux - 4.0 * self.bow * v * (1.0 - v))
        };
        let stick = |t: f64, q: f64| t >= -1.0 && t <= n && q.abs() <= w / 2.0;
        // a frill where the paper ends
        let frill = |t: f64, q: f64| {
            (t - n * self.grip).abs() <= 2.2
                && q.abs() <= w / 2.0 + 2.2
                && (q.round_ties_even() as i64 % 2 == 0 || q.abs() < w / 2.0)
        };
        let m = s.mask(|x, y| {
            let (t, q) = place(x, y);
            stick(t, q) || frill(t, q)
        });
        s.over_ink(&m);
        let low = if -uy * 0.55 + ux * 0.83 > 0.0 { 1.0 } else { -1.0 };
        for (x, y, i) in s.spots() {
            if !m[i] {
                continue;
            }
            let (t, q) = place(x, y);
            let dark = q * low > w / 2.0 - 2.0;
            let c = if frill(t, q) {
                b'c'
            } else if t < n * self.grip {
                // the paper is wound on, so its stripes are slanted
                b"pcy"[((t + q * 0.8) / 7.0).floor().rem_euclid(3.0) as usize]
            } else {
                b'w'
            };
            s.set(i, if dark { tones(c).1 } else { c });
        }
        yarn(
            s,
            self.head,
            self.r,
            dmath::atan2(uy, ux) - dmath::atan2(4.0 * self.bow, n),
            self.flat,
        );
    }
}

/// The head: a ball of wool at `c`, not a sweet. No gloss: threads that run from pole to pole along the stick (`th`), a
/// second winding across them, loose ends that break its edge, and a cord round its neck. `r` is half its width across the
/// stick.
pub(super) fn yarn(s: &mut Can, c: P2, r: f64, th: f64, flat: f64) {
    let (ux, uy) = (dmath::cos(th), dmath::sin(th));
    let along = r * 0.86 * if flat >= 1.0 { 1.0 } else { (2.0 - flat).sqrt() };
    let across = r * flat;
    let place = |x: f64, y: f64| {
        let (x, y) = (x - c.0, y - c.1);
        (x * ux + y * uy, -x * uy + y * ux)
    };
    let wool = |l: f64, q: f64| {
        let (a, b) = (l / along, q / across);
        a * a + b * b <= 1.0
    };
    let neck = |l: f64, q: f64| (l + along + 1.2).abs() <= 1.9 && q.abs() <= 5.0;
    let m = s.mask(|x, y| {
        let (l, q) = place(x, y);
        wool(l, q) || neck(l, q)
    });
    s.over_ink(&m);
    for (x, y, i) in s.spots() {
        if !m[i] {
            continue;
        }
        let (l, q) = place(x, y);
        if !wool(l, q) {
            s.set(
                i,
                if q.round_ties_even() as i64 % 2 == 0 {
                    b'C'
                } else {
                    b'c'
                },
            );
            continue;
        }
        let (a, b) = (l / along, q / across);
        // which thread it is on, evenly round the ball
        let v = (b / (1.0 - a * a).clamp(1e-6, 1.0).sqrt()).clamp(-1.0, 1.0);
        let thread = ((dmath::asin(v) / PI * 2.0 + 1.0) * 4.5).rem_euclid(1.0);
        let mut k = if thread < 0.24 {
            b'T'
        } else if thread > 0.40 && thread < 0.68 {
            b'u'
        } else {
            b't'
        };
        // the second winding lies over the first
        let cross = (a * 0.55 - b * 0.75 - 0.10).abs();
        if cross < 0.20 {
            k = b't';
        }
        if (cross - 0.20).abs() < 1.1 / r {
            k = b'T';
        }
        if cross < 0.8 / r {
            k = b'u';
        }
        let dark = (x - c.0) / r * 0.62 + (y - c.1) / r * 0.78;
        k = match k {
            _ if dark > 0.86 => b'T',
            b't' if dark > 0.66 => b'T',
            b'u' if dark > 0.46 => b't',
            k => k,
        };
        s.set(i, k);
    }
    for i in 0..7 {
        // fluff
        let t = (f64::from(i) * 51.0 + 13.0) / 180.0 * PI;
        let d = (dmath::cos(t) * r * 0.95, dmath::sin(t) * r * 0.95);
        let (a, b) = ((d.0 * ux + d.1 * uy) / along, (-d.0 * uy + d.1 * ux) / across);
        let k = 1.06 / dmath::hypot(a, b).max(1e-6);
        let p = (c.0 + d.0 * k, c.1 + d.1 * k);
        s.dot(
            if (2..=5).contains(&i) { b't' } else { b'T' },
            p.0.round_ties_even() as i64,
            p.1.round_ties_even() as i64,
        );
    }
}

/// The bandana round a ball.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bandana {
    /// The cloth's middle, how wide and how high it is.
    pub(super) at: P2,
    pub(super) w: f64,
    pub(super) h: f64,
    /// Which way its wearer looks: to the right, 90 degrees is at us.
    pub(super) face: f64,
    pub(super) tilt: f64,
    /// How fast the wearer goes (up to 1): the tails fly the other way.
    pub(super) v: P2,
    pub(super) wave: f64,
    pub(super) tail: f64,
    /// Two shut eyes behind the cloth. (None on a headband.)
    pub(super) eyes: bool,
}

impl Bandana {
    /// Over the eyes of a ball with its middle at `c`, `k` times its usual size.
    pub(super) fn on(c: P2, face: f64) -> Bandana {
        Bandana {
            at: (c.0, c.1 - 11.0),
            w: 60.0,
            h: 16.0,
            face,
            tilt: 0.0,
            v: (0.0, 0.0),
            wave: 0.0,
            tail: 32.0,
            eyes: true,
        }
    }

    /// Pushed up to a headband.
    pub(super) fn up(self) -> Bandana {
        Bandana {
            at: (self.at.0, self.at.1 - 8.0),
            w: 54.0,
            h: 9.0,
            eyes: false,
            ..self
        }
    }

    pub(super) fn paper(&self) -> Can {
        Can::round(self.at, self.w / 2.0 + self.tail + 12.0, self.h + self.tail + 14.0)
    }

    /// Where the knot is, and whether it is on our side of the ball.
    fn knot(&self) -> (P2, bool) {
        let r = self.w / 2.0;
        let k = self.face + PI;
        let (ck, sk) = (dmath::cos(k), dmath::sin(k));
        let front = sk > -0.35;
        let kx = if front {
            self.at.0 + ck * r
        } else {
            // it is behind the ball: the tails still show at one side
            let to = if ck.abs() < 0.2 { self.v.0 } else { -ck };
            self.at.0 + if to >= 0.0 { -r * 0.94 } else { r * 0.94 }
        };
        let hang = if !front {
            0.0
        } else if sk > 0.0 {
            5.0 * sk
        } else {
            -2.0
        };
        ((kx, self.at.1 + self.tilt * (kx - self.at.0) + hang), front)
    }

    fn tails(&self, s: &mut Can) {
        let (k, front) = self.knot();
        let mut b = (-self.v.0 - 0.6 * dmath::cos(self.face), -self.v.1 + 0.30);
        if !front {
            b.0 += if k.0 < self.at.0 { -0.9 } else { 0.9 };
        }
        let n = dmath::hypot(b.0, b.1).max(1e-6);
        let base = dmath::atan2(b.1 / n, b.0 / n);
        for (j, c) in [(1.0, b'R'), (0.0, b'r')] {
            let a = base + (j * 2.0 - 1.0) * 0.42;
            let (ax, ay) = (dmath::cos(a), dmath::sin(a));
            let long = self.tail - 6.0 * j;
            let at = |t: f64| {
                let o = dmath::sin(t * 5.2 + self.wave + j * 2.0) * 3.2 * t;
                (k.0 + ax * long * t - ay * o, k.1 + ay * long * t + ax * o)
            };
            let (mut up, mut down) = (Vec::new(), Vec::new());
            for i in 0..9 {
                let t = f64::from(i) / 8.0;
                let (p, w) = (at(t), 2.0 + 3.0 * t);
                up.push((p.0 - ay * w, p.1 + ax * w));
                down.push((p.0 + ay * w, p.1 - ax * w));
            }
            // a swallow's tail
            let (e, f) = (up[8], down[8]);
            up.push(((e.0 + f.0) / 2.0 - ax * 5.0, (e.1 + f.1) / 2.0 - ay * 5.0));
            up.extend(down.into_iter().rev());
            let mut m = s.poly(&up);
            for (x, y) in [(1, 0), (0, 1)] {
                let (a, b) = (s.shift(&m, x, y), s.shift(&m, -x, -y));
                for i in 0..m.len() {
                    m[i] &= a[i] || b[i];
                }
            }
            s.part(
                &m,
                c,
                Shade {
                    light: false,
                    tone: Some(b'R'),
                    ..PLAIN
                },
            );
            for i in [3.0, 6.0] {
                let p = at(i / 8.0);
                if let Some(i) = s.place(p.0 as i64, p.1 as i64)
                    && m[i]
                {
                    s.set(i, if c == b'r' { b'c' } else { b'C' });
                }
            }
        }
    }

    /// What of it is behind the ball: draw it before that.
    pub(super) fn behind(&self, s: &mut Can) {
        if !self.knot().1 {
            self.tails(s);
        }
    }

    /// What of it is in front of the ball.
    pub(super) fn front(&self, s: &mut Can) {
        let (knot, front) = self.knot();
        if front {
            self.tails(s);
        }
        let (c, r, h) = (self.at, self.w / 2.0, self.h);
        // it hangs a little lower in front
        let line = |x: f64| {
            let u = (x - c.0) / r;
            c.1 + self.tilt * (x - c.0) + 5.0 * (1.0 - u * u)
        };
        let place = |x: f64, y: f64| {
            let u = (x - c.0) / r;
            (u, y - (line(x) - 0.1 * (1.0 - u * u)).round_ties_even())
        };
        let m = s.mask(|x, y| {
            let (u, v) = place(x, y);
            u.abs() <= 1.0 && v.abs() <= h / 2.0 * (1.0 - 0.16 * u * u)
        });
        s.over_ink(&m);
        for (x, y, i) in s.spots() {
            if m[i] {
                let (u, v) = place(x, y);
                s.set(
                    i,
                    if v > h / 2.0 - 3.2 || u > 0.84 {
                        b'R'
                    } else if v < -h / 2.0 + 2.2 && u < 0.55 {
                        b'q'
                    } else {
                        b'r'
                    },
                );
            }
        }
        // cream dots in two rows, turned with the head
        for (row, yo) in [(0.0, -h * 0.24), (1.0, h * 0.30)] {
            for k in 0..16 {
                let off = (f64::from(k) * 22.5 + row * 11.25) / 180.0 * PI;
                let a = off + self.face;
                let eye = [0.42, -0.42].iter().any(|e| (off - e).abs() < 0.30) || off > 6.0;
                if dmath::sin(a) < 0.12 || (self.eyes && row > 0.5 && eye) {
                    continue;
                }
                let x = dmath::cos(a) * r * 0.97;
                let (xi, yi) = (
                    (c.0 + x).round_ties_even() as i64,
                    (line(c.0 + x) + yo).round_ties_even() as i64,
                );
                for q in [xi, xi + 1] {
                    if let Some(i) = s.place(q, yi)
                        && m[i]
                    {
                        s.set(i, b'c');
                    }
                }
            }
        }
        if self.eyes {
            for e in [-0.42, 0.42] {
                let a = self.face + e;
                if dmath::sin(a) < 0.25 {
                    continue;
                }
                let x = c.0 + dmath::cos(a) * r * 0.92;
                let (ex, ey) = (x.round_ties_even() as i64, (line(x) + 1.0).round_ties_even() as i64);
                let n = (4.0 * dmath::sin(a).max(0.55)).round_ties_even() as i64;
                for q in -n..=n {
                    let y = ey
                        + if q.abs() >= n {
                            0
                        } else if q.abs() >= n - 1 {
                            1
                        } else {
                            2
                        };
                    s.dot(b'K', ex + q, y);
                }
            }
        }
        if front {
            let m = s.ell(knot, 4.4, 5.2);
            s.part(&m, b'r', PLAIN);
            let (x, y) = (knot.0 as i64, knot.1 as i64);
            for (dx, dy) in [(1, 0), (0, 1), (1, 1)] {
                s.dot(b'R', x + dx, y + dy);
            }
            s.dot(b'c', x - 2, y - 2);
        }
    }
}

/// The solid crescent behind the mallet's head, round `c` with the radius `r`, from the angle `a0` to `a1` (either way round,
/// less than one turn): as thin as a line where it begins, `w` pixels wide at its end, `sy` as high as it is wide.
#[allow(dead_code, clippy::too_many_arguments)] // the other turns' own swings
pub(super) fn crescent(s: &mut Can, c: P2, r: f64, a0: f64, a1: f64, w: f64, sy: f64) {
    let all = (a1 - a0).abs().clamp(1e-3, TAU);
    for (x, y, i) in s.spots() {
        let (dx, dy) = (x - c.0, (y - c.1) / sy.max(0.05));
        let far = dmath::hypot(dx, dy);
        if far > r || far < r - 3.0 - w {
            continue;
        }
        let a = dmath::atan2(dy, dx);
        let f = if a1 > a0 { a - a0 } else { a0 - a }.rem_euclid(TAU) / all;
        if f > 1.0 {
            continue;
        }
        let wide = w * f * dmath::pow(f, 0.3);
        if far >= r - 1.0 - 0.42 * wide {
            s.set(i, b'W');
        } else if far >= r - 3.0 - wide {
            s.set(i, b'u');
        }
    }
}

/// A star of `n` spikes at `c`, `r` pixels big, its notches at `k` of that, turned by `th`.
pub(super) fn spike(s: &mut Can, c: P2, r: f64, col: u8, n: usize, k: f64, th: f64) {
    if r < 2.0 {
        return;
    }
    let p: Vec<P2> = (0..2 * n)
        .map(|i| step(c, th + PI * i as f64 / n as f64, if i % 2 == 0 { r } else { r * k }))
        .collect();
    let m = s.poly(&p);
    s.fill(&m, col);
}
