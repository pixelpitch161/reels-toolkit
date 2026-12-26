//! His guitars: whole, seen from the front ([`Guitar::whole`]); worn, with somebody's ball through the lower bout
//! ([`Guitar::worn`]); the shadow of one ([`Guitar::shape`]); and what is left of one ([`piece`]).
//!
//! A guitar's own frame: `u` along it from the tail (0) over the body (104) to the end of the head (154), `v` across it; `v` is
//! plus on the treble side, where the pickguard is. In pixels of the drawings (a ball with its ring 60 across), scaled by `k`. True to
//! the thing: strings end at a bridge, four of them wound and two plain, three pegs a side, and it is never mirrored.

use bf_core::dmath;
use bf_picture::camera::V3;
use bf_picture::img::Img;

use super::kit::{CREAM, FRESH, Mask, OUT, P2, Stamp, WHITE, fill, line, mix, polar, rnd, round};

/// The middle of the lower bout along the guitar: where the ball goes through.
pub(super) const MID: f64 = 38.0;
const BODY: f64 = 104.0;
const NECK: f64 = 50.0;
pub(super) const LEN: f64 = BODY + NECK;
/// Half the lower bout.
const HALF: f64 = 46.0;
/// The sound hole of one that is whole, and of one that somebody wears (further up, or the ball would swallow it).
pub(super) const HOLE: f64 = 72.0;
const HOLE_WORN: f64 = 81.0;

/// What one is made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Guitar {
    /// The top, from its middle to its edge.
    pub(super) top: [V3; 3],
    /// The side: its wall and the lit row of it.
    pub(super) side: [V3; 2],
    /// The neck and head, the fretboard, the pickguard.
    pub(super) neck: V3,
    pub(super) board: V3,
    pub(super) guard: V3,
    /// Scratches (an old one), a brass plate (the museum's), a mirror's shine.
    pub(super) worn_out: bool,
    pub(super) plate: bool,
    pub(super) shiny: bool,
}

const ROSEWOOD: [V3; 2] = [[98.0, 48.0, 30.0], [140.0, 74.0, 44.0]];
const HEAD: V3 = [110.0, 52.0, 32.0];
const BOARD: V3 = [70.0, 34.0, 26.0];
const TORTOISE: V3 = [96.0, 40.0, 26.0];

/// His own: a sunburst.
pub(super) const SUNBURST: Guitar = Guitar {
    top: [[238.0, 184.0, 112.0], [212.0, 130.0, 62.0], [150.0, 66.0, 34.0]],
    side: ROSEWOOD,
    neck: HEAD,
    board: BOARD,
    guard: TORTOISE,
    worn_out: false,
    plate: false,
    shiny: false,
};

impl Guitar {
    /// The guitar with price tag `tag` (`bf_sim`'s numbers), against an enemy of colour `foe`.
    pub(super) fn of(tag: i64, foe: V3) -> Guitar {
        let g = SUNBURST;
        match tag {
            0 => Guitar {
                top: [[222.0, 190.0, 142.0], [196.0, 150.0, 98.0], [150.0, 104.0, 64.0]],
                worn_out: true,
                ..g
            },
            1 => Guitar {
                top: [[62.0, 60.0, 78.0], [40.0, 38.0, 54.0], [22.0, 20.0, 32.0]],
                side: [[30.0, 26.0, 38.0], [84.0, 82.0, 104.0]],
                neck: [50.0, 40.0, 44.0],
                guard: [228.0, 226.0, 232.0],
                ..g
            },
            2 => Guitar {
                top: [[255.0, 226.0, 120.0], [240.0, 180.0, 44.0], [176.0, 112.0, 16.0]],
                side: [[140.0, 84.0, 10.0], [255.0, 226.0, 120.0]],
                neck: [196.0, 132.0, 28.0],
                board: [96.0, 56.0, 16.0],
                guard: [255.0, 244.0, 190.0],
                shiny: true,
                ..g
            },
            3 => {
                // the enemy's own colour; never red, which is the pick's
                let red = foe[0] > 150.0 && foe[1] < 90.0 && foe[2] < 100.0;
                let c = if red { foe.map(|v| v * 0.45) } else { foe };
                let bright = c.iter().sum::<f64>() / 3.0;
                let c = if bright > 215.0 { c.map(|v| v * 0.88) } else { c };
                Guitar {
                    top: [mix(c, WHITE, 0.4), c, c.map(|v| v * 0.55)],
                    side: [c.map(|v| v * 0.36), c.map(|v| v * 0.62)],
                    ..g
                }
            }
            4 => Guitar {
                top: [[158.0, 100.0, 54.0], [118.0, 66.0, 36.0], [72.0, 36.0, 22.0]],
                side: [[60.0, 30.0, 20.0], [100.0, 56.0, 34.0]],
                neck: [78.0, 40.0, 26.0],
                board: [46.0, 24.0, 20.0],
                plate: true,
                worn_out: true,
                ..g
            },
            _ => g,
        }
    }
}

/// Half the body's width at `u`.
fn half(u: f64, hw: f64) -> f64 {
    const K: [(f64, f64); 14] = [
        (0.0, 0.0),
        (2.0, 0.38),
        (6.0, 0.62),
        (14.0, 0.85),
        (26.0, 0.985),
        (38.0, 0.98),
        (50.0, 0.86),
        (62.0, 0.70),
        (72.0, 0.675),
        (82.0, 0.74),
        (90.0, 0.735),
        (95.0, 0.62),
        (98.0, 0.42),
        (100.0, 0.16),
    ];
    let x = u / BODY * 100.0;
    if !(0.0..=100.0).contains(&x) {
        return 0.0;
    }
    let i = K.partition_point(|k| k.0 <= x).clamp(1, K.len() - 1);
    let (a, b) = (K[i - 1], K[i]);
    hw * (a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0))
}

/// How a guitar lies on the picture: the point `u0` of its axis at `at`, its head towards `ang` (0 to the right, down is plus), `k` times
/// its size, flattened down the picture by `sq` (1: we see it from the front).
#[derive(Clone, Copy, Debug)]
pub(super) struct Lie {
    pub(super) at: P2,
    pub(super) u0: f64,
    pub(super) ang: f64,
    pub(super) k: f64,
    pub(super) sq: f64,
}

impl Lie {
    fn uv(&self) -> impl Fn(f64, f64) -> (f64, f64) + '_ {
        let (c, s) = (dmath::cos(self.ang), dmath::sin(self.ang));
        move |x, y| {
            let (dx, dy) = ((x - self.at.0) / self.k, (y - self.at.1) / self.k / self.sq);
            (dx * c + dy * s + self.u0, -dx * s + dy * c)
        }
    }

    /// The point (`u`, `v`) of the guitar on the picture.
    pub(super) fn p(&self, u: f64, v: f64) -> P2 {
        let (c, s) = (dmath::cos(self.ang), dmath::sin(self.ang));
        let u = u - self.u0;
        (
            self.at.0 + (u * c - v * s) * self.k,
            self.at.1 + (u * s + v * c) * self.k * self.sq,
        )
    }

    fn stamp(&self) -> Stamp {
        let far = (LEN - self.u0).max(self.u0) * self.k + 16.0;
        Stamp::new(self.at, far, far)
    }
}

/// The parts of one.
struct Parts {
    body: Mask,
    neck: Mask,
    head: Mask,
    pegs: Mask,
}

impl Parts {
    fn of(st: &Stamp, l: &Lie) -> Parts {
        let uv = l.uv();
        let fits = |f: &dyn Fn(f64, f64) -> bool| {
            st.mask(|x, y| {
                let (u, v) = uv(x, y);
                f(u, v)
            })
        };
        let end = BODY + NECK;
        Parts {
            body: fits(&|u, v| (0.0..=BODY).contains(&u) && v.abs() < half(u, HALF)),
            neck: fits(&|u, v| u > BODY - 6.0 && u < end - 18.0 && v.abs() < 6.5),
            head: fits(&|u, v| u >= end - 19.0 && u < end && v.abs() < 8.5 + (u - (end - 19.0)) * 0.12),
            pegs: fits(&|u, v| {
                [4.0, 10.0, 16.0].iter().any(|p| {
                    let (a, b) = (u - (end - 19.0 + p), v.abs() - 12.5);
                    a * a + b * b < 2.7 * 2.7
                })
            }),
        }
    }

    fn all(&self) -> Mask {
        self.body.or(&self.neck).or(&self.head).or(&self.pegs)
    }
}

impl Guitar {
    /// Its shape alone, for its shadow.
    pub(super) fn shape(l: &Lie) -> (Stamp, Mask) {
        let st = l.stamp();
        let m = Parts::of(&st, l).all();
        (st, m)
    }

    /// The guitar without anything on its top but the hole, which is at `hole`; `hr` wide to each side; with a wall `wall` pixels high below it.
    fn base(&self, l: &Lie, hole: f64, hr: f64, wall: usize) -> (Stamp, Parts) {
        let mut st = l.stamp();
        let q = Parts::of(&st, l);
        let all = q.all();
        // the box's side: what shows under its lower edge
        let mut side = all.down(1);
        for i in 2..=wall {
            side = side.or(&if i < 4 { all.down(i) } else { q.body.down(i) });
        }
        st.paint(&side.or(&all).grow(1), OUT);
        let shown = side.cut(&all);
        st.paint(&shown, self.side[0]);
        st.paint(&q.body.down(2).cut(&q.body).and(&shown), self.side[1]);
        // the top: a cream line, then three steps from the edge to the middle
        st.paint(&q.body, CREAM);
        let n = |v: f64| ((v * l.k).round() as usize).max(1);
        st.paint(&q.body.shrink(2), self.top[2]);
        st.paint(&q.body.shrink(2 + n(4.0)), self.top[1]);
        let mid = q.body.shrink(2 + n(10.0));
        let uv = l.uv();
        let top = self.top[0];
        let (worn_out, shiny) = (self.worn_out, self.shiny);
        st.shade(&mid, |x, y| {
            let (u, v) = uv(x, y);
            if shiny && ((u + v * 0.7).rem_euclid(46.0) < 7.0 || (u + v * 0.7).rem_euclid(46.0) > 43.5) {
                return mix(top, WHITE, 0.75);
            }
            if worn_out && ((u - v * 0.4 - 22.0).abs() < 0.9 && v < -4.0 || (u + v * 0.6 - 60.0).abs() < 0.8 && v > 6.0)
            {
                return mix(top, WHITE, 0.45);
            }
            if v.floor().rem_euclid(5.0) == 0.0 {
                top.map(|c| c * 0.94)
            } else {
                top
            }
        });
        // the hole and its rosette
        let disc = |st: &Stamp, r: f64| {
            st.mask(|x, y| {
                let (u, v) = uv(x, y);
                (u - hole) * (u - hole) + v * v < r * r
            })
        };
        let rings = [
            (hr + 4.0, OUT),
            (hr + 3.0, CREAM),
            (hr + 1.0, OUT),
            (hr, [24.0, 12.0, 14.0]),
        ];
        for (r, col) in rings {
            let m = disc(&st, r).and(&q.body);
            st.paint(&m, col);
        }
        (st, q)
    }

    /// Neck, frets, head, pegs.
    fn neck(&self, st: &mut Stamp, q: &Parts, l: &Lie, hole: f64) {
        let uv = l.uv();
        let end = BODY + NECK;
        st.paint(&q.neck.cut(&q.body), OUT);
        let fb = st.mask(|x, y| {
            let (u, v) = uv(x, y);
            u > hole + 9.0 && u < end - 19.0 && v.abs() < 5.5
        });
        let board = self.board;
        st.shade(&fb, |x, y| {
            let (u, _) = uv(x, y);
            if (u - 91.0).rem_euclid(7.0) < 1.0 / l.k.min(1.0) {
                [214.0, 214.0, 206.0]
            } else {
                board
            }
        });
        st.paint(&q.head, self.neck);
        st.paint(&q.head.cut(&q.head.shrink(1)), OUT);
        st.paint(&q.pegs, [226.0, 232.0, 240.0]);
    }

    /// The bridge at `at`, and the six strings from it over the hole and up the neck; `shake`: how far they swing (pixels).
    fn strings(st: &mut Stamp, l: &Lie, at: f64, hole: f64, broken: bool, shake: f64) {
        let uv = l.uv();
        let fits = |st: &Stamp, f: &dyn Fn(f64, f64) -> bool| {
            st.mask(|x, y| {
                let (u, v) = uv(x, y);
                f(u, v)
            })
        };
        let br = fits(st, &|u, v| (u - at).abs() < 3.4 && v.abs() < 15.0);
        st.paint(&br.grow(1), OUT);
        st.paint(&br, [98.0, 48.0, 30.0]);
        let end = BODY + NECK - 12.0;
        for i in 0..6 {
            // the low ones are on the bass side; the two plain ones are the thin, bright ones
            let v0 = -7.5 + 3.0 * f64::from(i);
            let col: V3 = if i < 4 {
                [236.0, 206.0, 138.0]
            } else {
                [244.0, 244.0, 250.0]
            };
            if broken && i >= 4 {
                continue;
            }
            let w = (0.55 / l.k).max(0.5);
            let m = fits(st, &|u, v| {
                if !(u > at && u < end) {
                    return false;
                }
                // they run together towards the nut
                let q = ((u - at) / (end - at)).clamp(0.0, 1.0);
                let sway = shake * dmath::sin(bf_core::dmath::PI * q) * if i % 2 == 0 { 1.0 } else { -1.0 };
                (v - (v0 * (1.0 - 0.45 * q) + sway)).abs() < w
            });
            st.paint(&m, col);
        }
        for i in 0..6 {
            let v0 = -10.0 + 4.0 * f64::from(i);
            let m = fits(st, &|u, v| (u - at) * (u - at) + (v - v0) * (v - v0) < 1.5);
            st.paint(&m, CREAM);
        }
        let _ = hole;
    }

    /// The whole guitar, its front to us.
    pub(super) fn whole(&self, l: &Lie, wall: usize, shake: f64) -> Stamp {
        let (mut st, q) = self.base(l, HOLE, 10.0, wall);
        let uv = l.uv();
        let pg = st.mask(|x, y| {
            let (u, v) = uv(x, y);
            let (a, b) = ((u - 60.0) / 15.0, (v - 17.0) / 10.0);
            let d = (u - HOLE) * (u - HOLE) + v * v;
            a * a + b * b < 1.0 && d > 15.0 * 15.0
        });
        st.paint(&pg.grow(1).and(&q.body), OUT);
        st.paint(&pg.and(&q.body), self.guard);
        if self.plate {
            let m = st.mask(|x, y| {
                let (u, v) = uv(x, y);
                (u - 14.0).abs() < 5.0 && v.abs() < 14.0
            });
            st.paint(&m.grow(1), OUT);
            st.shade(&m, |x, y| {
                let (u, v) = uv(x, y);
                if (u - 14.0).abs() < 1.0 && v.abs() < 10.0 {
                    [150.0, 96.0, 24.0]
                } else {
                    [252.0, 206.0, 72.0]
                }
            });
        }
        self.neck(&mut st, &q, l, HOLE);
        Self::strings(&mut st, l, 46.0, HOLE, false, shake);
        st
    }

    /// His biggest: its hole is `hr` to each side, wide enough for somebody to sit in. What lies behind them (the dark in it), and the guitar round
    /// them with its strings.
    pub(super) fn giant(&self, l: &Lie, hr: f64, wall: usize, shake: f64) -> (Stamp, Stamp) {
        let (mut st, q) = self.base(l, HOLE, hr, wall);
        let uv = l.uv();
        let pg = st.mask(|x, y| {
            let (u, v) = uv(x, y);
            let (a, b) = ((u - 60.0) / 17.0, (v - 22.0) / 11.0);
            let d = (u - HOLE) * (u - HOLE) + v * v;
            a * a + b * b < 1.0 && d > (hr + 4.5) * (hr + 4.5)
        });
        st.paint(&pg.grow(1).and(&q.body), OUT);
        st.paint(&pg.and(&q.body), self.guard);
        self.neck(&mut st, &q, l, HOLE + hr - 9.0);
        let hole = st.mask(|x, y| {
            let (u, v) = uv(x, y);
            (u - HOLE) * (u - HOLE) + v * v < hr * hr
        });
        let mut dark = st.clone();
        dark.clear(&hole.not());
        st.clear(&hole);
        Self::strings(&mut st, l, 45.0, HOLE, false, shake);
        (dark, st)
    }

    /// The guitar somebody wears, `ball` their radius with the health ring (pixels): what lies behind the ball, and what lies over it. `u0` of its [`Lie`] is
    /// [`MID`], at the ball's middle on the picture. `shake`: how far the strings swing. `seed`: how it broke.
    pub(super) fn worn(&self, l: &Lie, ball: f64, shake: f64, seed: u64) -> (Stamp, Stamp) {
        let wall = (8.0 * l.k).round() as usize;
        let (mut st, q) = self.base(l, HOLE_WORN, 10.0, wall);
        let uv = l.uv();
        let clear = |u: f64, v: f64| (u - HOLE_WORN) * (u - HOLE_WORN) + v * v > 14.5 * 14.5;
        // the hole it was torn open to: wider than the ball, and split along the grain at both ends
        let r = ball / l.k + 3.0;
        let splits = [
            (-22.0, 7.0),
            (-13.0, 12.0),
            (-3.0, 6.0),
            (7.0, 13.0),
            (16.0, 8.0),
            (24.0, 10.0),
        ];
        let inner = q.body.shrink(3);
        let op = st.mask(|x, y| {
            let (u, v) = uv(x, y);
            if !clear(u, v) {
                return false;
            }
            let du = u - MID;
            if du * du + v * v < r * r {
                return true;
            }
            splits.iter().enumerate().any(|(i, &(vv, len))| {
                let len = len * (0.7 + 0.6 * rnd(seed + i as u64, 1));
                let ex = (r * r - vv * vv).max(0.0).sqrt();
                let uu = du.abs();
                uu > ex - 6.0 && uu < ex + len && (v - vv).abs() < 2.6 * (1.0 - ((uu - ex) / len).clamp(0.0, 1.0)) + 0.2
            })
        });
        let op = op.and(&inner);
        let on_top = st.mask(|x, y| {
            let (u, v) = uv(x, y);
            clear(u, v)
        });
        st.paint(&op.grow(2).and(&q.body).and(&on_top), FRESH);
        st.paint(&op.grow(1).and(&q.body).and(&on_top), OUT);
        st.paint(&op, [40.0, 20.0, 18.0]);
        self.neck(&mut st, &q, l, HOLE_WORN);
        // ---- over the ball: the wood in front of it, splinters over its ring, the bridge wedged against it
        let mut front = st.clone();
        let low = l.at.1 + 0.52 * ball;
        let lip = q.body.cut(&op).and(&st.mask(|_, y| y > low));
        front.clear(&lip.not());
        let mut spl: Vec<Mask> = Vec::new();
        for s in [-1.0, 1.0] {
            for (vv, len) in [(-15.0, 15.0), (-2.0, 18.0), (11.0, 14.0)] {
                if s > 0.0 && vv == -2.0 {
                    continue;
                }
                let len = len * (0.8 + 0.4 * rnd(seed + 31, (vv + 20.0) as u64 + if s > 0.0 { 50 } else { 0 }));
                let bx = s * ((r + 2.0) * (r + 2.0) - vv * vv).max(0.0).sqrt();
                spl.push(st.mask(|x, y| {
                    let (u, v) = uv(x, y);
                    let uu = (u - MID - bx) * -s;
                    uu > 0.0 && uu < len && (v - vv).abs() < 2.4 * (1.0 - uu / len) + 0.1
                }));
            }
        }
        for m in &spl {
            front.paint(&m.grow(1), OUT);
            front.paint(m, FRESH);
        }
        Self::strings(&mut front, l, MID + r - 3.0, HOLE_WORN, true, shake);
        // (over the neck and the hole the strings are the back's; here only the bridge's part is needed, but both lie right)
        (st, front)
    }

    /// The two plain strings of a worn one, broken and curled.
    pub(super) fn curls(&self, arr: &mut Img<f32>, l: &Lie, wag: f64) {
        for (v0, b) in [(4.5, 1.0), (7.5, 1.5)] {
            let mut was: Option<P2> = None;
            for (w, col) in [(3.0, OUT), (1.3, [244.0, 244.0, 250.0])] {
                for i in 0..=14 {
                    let t = 2.2 * f64::from(i) / 14.0;
                    let q = l.p(
                        HOLE_WORN + 6.0 - 6.0 * dmath::sin(t * 2.2 + wag) * b + t * 2.0,
                        v0 + b * 7.0 * t,
                    );
                    if let Some(p) = was {
                        line(arr, p, q, w, col, 1.0);
                    }
                    was = Some(q);
                }
                was = None;
            }
        }
    }
}

/// How many pieces a guitar bursts into.
pub(super) const PIECES: usize = 7;

/// Piece `i` of guitar `g`: 0 the head with its pegs, 1 half the neck, 2 a bent side, 3 a bit of the top with half the hole, 4 the bridge, then
/// splinters. Its middle at `c`, turned by `th`, `k` times its size.
pub(super) fn piece(arr: &mut Img<f32>, g: &Guitar, i: usize, c: P2, th: f64, k: f64) {
    let q = |x: f64, y: f64| {
        let (co, si) = (dmath::cos(th), dmath::sin(th));
        (c.0 + (x * co - y * si) * k, c.1 + (x * si + y * co) * k)
    };
    let mut poly = |pts: &[(f64, f64)], col: V3| {
        let p: Vec<P2> = pts.iter().map(|&(x, y)| q(x, y)).collect();
        for j in 0..p.len() {
            line(arr, p[j], p[(j + 1) % p.len()], 3.0, OUT, 1.0);
        }
        fill(arr, &p, col, 1.0);
    };
    match i {
        0 => {
            poly(&[(-10.0, -7.0), (10.0, -9.0), (10.0, 9.0), (-10.0, 7.0)], g.neck);
            poly(&[(-16.0, -4.0), (-10.0, -5.0), (-10.0, 5.0), (-13.0, 2.0)], FRESH);
            for x in [-5.0, 1.0, 7.0] {
                for y in [-12.0, 12.0] {
                    let p = q(x, y);
                    round(p, 3.2 * k, 3.2 * k, |x, y, _| super::kit::put(arr, x, y, OUT, 1.0));
                    round(p, 2.2 * k, 2.2 * k, |x, y, _| {
                        super::kit::put(arr, x, y, [226.0, 232.0, 240.0], 1.0)
                    });
                }
            }
        }
        1 => {
            poly(
                &[(-13.0, -5.0), (11.0, -5.0), (14.0, 0.0), (10.0, 5.0), (-13.0, 5.0)],
                g.board,
            );
            for x in [-9.0, -3.0, 3.0, 9.0] {
                line(arr, q(x, -4.0), q(x, 4.0), 1.2, [214.0, 214.0, 206.0], 1.0);
            }
            line(arr, q(11.0, -4.0), q(13.0, 0.0), 2.0, FRESH, 1.0);
        }
        2 => {
            let bow = |r: f64| -> Vec<(f64, f64)> {
                (0..=8)
                    .map(|j| {
                        let a = -0.9 + 1.8 * f64::from(j) / 8.0;
                        (r * dmath::sin(a), 16.0 - r * dmath::cos(a))
                    })
                    .collect()
            };
            let mut pts = bow(20.0);
            pts.extend(bow(13.0).into_iter().rev());
            poly(&pts, g.side[1]);
            let edge = bow(18.5);
            for w in edge.windows(2) {
                line(arr, q(w[0].0, w[0].1), q(w[1].0, w[1].1), 1.6, CREAM, 1.0);
            }
        }
        3 => {
            poly(
                &[
                    (-12.0, -8.0),
                    (4.0, -10.0),
                    (13.0, -3.0),
                    (8.0, 9.0),
                    (-6.0, 8.0),
                    (-9.0, 1.0),
                ],
                g.top[1],
            );
            let p = q(8.0, 9.0);
            for (r, col) in [(8.5, CREAM), (6.0, OUT)] {
                round(p, r * k, r * k, |x, y, _| {
                    let (dx, dy) = (x as f64 - c.0, y as f64 - c.1);
                    if dx * dx + dy * dy < 160.0 * k * k {
                        super::kit::put(arr, x, y, col, 1.0);
                    }
                });
            }
            line(arr, q(-12.0, -8.0), q(4.0, -10.0), 2.0, FRESH, 1.0);
        }
        4 => {
            poly(
                &[
                    (-11.0, -3.0),
                    (11.0, -3.0),
                    (13.0, 0.0),
                    (11.0, 3.0),
                    (-11.0, 3.0),
                    (-13.0, 0.0),
                ],
                [98.0, 48.0, 30.0],
            );
            for x in [-8.0, -4.8, -1.6, 1.6, 4.8, 8.0] {
                let p = q(x, 0.0);
                round(p, 1.2, 1.2, |x, y, _| super::kit::put(arr, x, y, CREAM, 1.0));
            }
        }
        _ => {
            let far = 7.0 + 3.0 * (i % 3) as f64;
            poly(
                &[(-far, -1.5), (far, 0.0), (-far, 2.0)],
                if i.is_multiple_of(2) { FRESH } else { g.top[1] },
            );
        }
    }
    let _ = polar;
}
