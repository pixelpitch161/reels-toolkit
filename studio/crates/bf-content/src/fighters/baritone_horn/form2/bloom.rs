//! A rose out of cloth, 236 pixels across: petals in rings, each with a gold edge, one pixel of ink, a rolled lip and a dark
//! throat, and the shadow of the ring above it. Shut it is a bud ([`Flower::bud`]), open it is the picture of the fight
//! ([`Flower::open`]).

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::img::Img;

use super::draw::{GOLD, INK, P2, WINE, lerp, pop, put, rnd, spans, ss};

/// Leaves, dark to light.
const LEAF: [V3; 5] = [
    [16.0, 52.0, 40.0],
    [28.0, 84.0, 50.0],
    [50.0, 124.0, 60.0],
    [92.0, 172.0, 78.0],
    [156.0, 214.0, 108.0],
];
/// The light on a lip.
const SHINE: V3 = [255.0, 122.0, 150.0];

/// How much shorter the floor is away from the camera.
const FLAT: f64 = 0.80;

/// A ring of petals: how far they reach (pixels), how many, the first one's place, how high they stand (pixels).
#[derive(Clone, Copy, Debug)]
struct Ring {
    r: f64,
    n: u32,
    off: f64,
    up: f64,
}

/// The rings of a bud, and of the open rose.
const BUD: [Ring; 5] = [
    ring(62.0, 3, 0.5, 0.0),
    ring(54.0, 3, 1.5, 1.0),
    ring(45.0, 3, 0.2, 3.0),
    ring(35.0, 3, 1.2, 5.0),
    ring(25.0, 3, 0.3, 7.0),
];
const OPEN: [Ring; 5] = [
    ring(118.0, 6, 0.30, 0.0),
    ring(100.0, 6, 0.82, 1.0),
    ring(82.0, 5, 0.35, 3.0),
    ring(65.0, 5, 0.98, 5.0),
    ring(49.0, 4, 0.50, 7.0),
];

const fn ring(r: f64, n: u32, off: f64, up: f64) -> Ring {
    Ring { r, n, off, up }
}

/// What a pixel of it is: nothing, ink, or a tone of one of its colours.
const NOTHING: u8 = 0;
const LINE: u8 = 1;
const RED: u8 = 10;
const RIM: u8 = 20;
const GREEN: u8 = 30;

/// A picture of its own, in tones: so a petal can throw its shadow on the one below.
struct Plate {
    x0: i64,
    y0: i64,
    px: Vec<u8>,
}

impl Plate {
    const W: i64 = 340;
    const H: i64 = 290;

    fn new(c: P2) -> Plate {
        Plate {
            x0: c.0.floor() as i64 - Self::W / 2,
            y0: c.1.floor() as i64 - Self::H / 2,
            px: vec![NOTHING; (Self::W * Self::H) as usize],
        }
    }

    fn i(&self, x: i64, y: i64) -> Option<usize> {
        let (x, y) = (x - self.x0, y - self.y0);
        (x >= 0 && y >= 0 && x < Self::W && y < Self::H).then(|| (y * Self::W + x) as usize)
    }

    fn fill(&mut self, pts: &[P2], what: u8) {
        spans(pts, |x, y| {
            if let Some(i) = self.i(x, y) {
                self.px[i] = what;
            }
        });
    }

    /// One tone darker, where there is something.
    fn shade(&mut self, pts: &[P2], by: P2) {
        let pts: Vec<P2> = pts.iter().map(|p| (p.0 + by.0, p.1 + by.1)).collect();
        spans(&pts, |x, y| {
            if let Some(i) = self.i(x, y) {
                let v = self.px[i];
                if v >= RED && !v.is_multiple_of(10) {
                    self.px[i] = v - 1;
                }
            }
        });
    }

    fn line(&mut self, a: P2, b: P2, what: u8, on: impl Fn(u8) -> bool) {
        super::draw::along(a, b, 1.0, |x, y, _, _| {
            if let Some(i) = self.i(x, y).filter(|&i| on(self.px[i])) {
                self.px[i] = what;
            }
        });
    }

    fn colour(v: u8) -> Option<V3> {
        let t = usize::from(v % 10);
        match v / 10 {
            0 if v == LINE => Some(INK),
            1 => Some(if t > 4 { SHINE } else { WINE[t] }),
            2 => Some(GOLD[t.min(4)]),
            3 => Some(LEAF[t.min(4)]),
            _ => None,
        }
    }

    fn lay(&self, arr: &mut Img<f32>, on: impl Fn(i64, i64) -> bool) {
        for (i, &v) in self.px.iter().enumerate() {
            if let Some(c) = Self::colour(v) {
                let (x, y) = (self.x0 + i as i64 % Self::W, self.y0 + i as i64 / Self::W);
                if on(x, y) {
                    put(arr, x, y, c, 1.0);
                }
            }
        }
    }
}

/// A petal's outline: `less` pixels inside its edge, `wide` of its width, down to `from` of its length.
struct Petal {
    c: P2,
    r: f64,
    a: f64,
    half: f64,
    i: u32,
}

impl Petal {
    /// The point `t` (-1 to 1) across it, on the line `r` pixels out.
    fn at(&self, r: f64, t: f64, wide: f64) -> P2 {
        let b = t.abs();
        // round, with a small point in its middle, and no two alike
        let k = (1.0 - 0.30 * dmath::exp(3.2 * dmath::ln(b.max(1e-6))))
            * (1.0 + 0.030 * dmath::sin(5.0 * t + f64::from(self.i) * 1.7))
            + 0.045 * dmath::exp(-(t / 0.13) * (t / 0.13));
        let a = self.a + self.half * wide * t;
        (
            self.c.0 + r * k * dmath::cos(a),
            self.c.1 - r * k * dmath::sin(a) * FLAT,
        )
    }

    fn shape(&self, r: f64, wide: f64, from: f64) -> Vec<P2> {
        const N: i32 = 24;
        let mut out: Vec<P2> = (0..=N)
            .map(|i| self.at(r, f64::from(i) / f64::from(N) * 2.0 - 1.0, wide))
            .collect();
        for s in [0.5, -0.5] {
            let a = self.a + self.half * s;
            out.push((self.c.0 + from * dmath::cos(a), self.c.1 - from * dmath::sin(a) * FLAT));
        }
        out
    }
}

/// The rose of one moment: what is behind whoever sits in it, and what is in front.
pub(super) struct Flower {
    back: Plate,
    front: Plate,
    pub(super) c: P2,
}

impl Flower {
    fn rings(&mut self, rings: &[Ring], from: f64) {
        let n = rings.len();
        for (li, q) in rings.iter().enumerate() {
            let c = (self.c.0, self.c.1 - q.up);
            let petals: Vec<Petal> = (0..q.n)
                .map(|i| Petal {
                    c,
                    r: q.r,
                    a: q.off + TAU * f64::from(i) / f64::from(q.n),
                    half: PI / f64::from(q.n) * 1.45,
                    i: i + li as u32 * 7,
                })
                // (those at the back first: each lies on the one behind it)
                .collect();
            let mut order: Vec<usize> = (0..petals.len()).collect();
            order.sort_by(|&a, &b| dmath::sin(petals[b].a).total_cmp(&dmath::sin(petals[a].a)));
            // the shadow of the whole ring on the one below
            if li > 0 {
                for p in &petals {
                    self.back.shade(&p.shape(p.r + 1.0, 1.0, from), (4.0, 5.0));
                }
            }
            for &i in &order {
                let p = &petals[i];
                let lit = (dmath::cos(p.a - 2.35) + 1.0) / 2.0;
                let b = ((1.0 + lit * 2.4) as u8 + u8::from(li + 1 == n)).min(3);
                let red = |t: u8| RED + t;
                let plate = &mut self.back;
                plate.shade(&p.shape(p.r + 1.5, 1.0, from), (3.0, 4.0));
                plate.fill(&p.shape(p.r + 1.0, 1.02, from), LINE);
                plate.fill(&p.shape(p.r, 0.985, from), RIM + if lit > 0.62 { 3 } else { 2 });
                if lit > 0.80 {
                    // the light runs along its edge
                    let edge: Vec<P2> = (0..=10)
                        .map(|k| p.at(p.r - 0.6, f64::from(k) * 0.12 - 0.75, 0.985))
                        .collect();
                    for w in edge.windows(2) {
                        plate.line(w[0], w[1], RIM + 4, |v| v >= RIM);
                    }
                }
                let lip = (0.055 * p.r).clamp(1.6, 4.0);
                plate.fill(&p.shape(p.r - lip, 0.94, from), red(b + 1));
                plate.fill(&p.shape(p.r - lip - 0.085 * p.r, 0.88, from), red(b));
                plate.fill(&p.shape(0.63 * p.r, 0.66, from), red(b.saturating_sub(1)));
                plate.fill(&p.shape(0.47 * p.r, 0.50, from), red(b.saturating_sub(2)));
                if p.r > 40.0 {
                    // its veins, and the shine on the lip of the brightest ones
                    for t in [-0.50, -0.22, 0.10, 0.38] {
                        let (a, z) = (
                            p.at(0.60 * p.r, t, 0.9),
                            p.at((0.80 + 0.05 * rnd(3, u64::from(p.i))) * p.r, t * 1.1, 0.9),
                        );
                        plate.line(a, z, red(b.saturating_sub(1)), |v| v == red(b));
                    }
                    if b == 3 {
                        let (a, z) = (p.at(p.r - lip - 2.5, -0.42, 0.9), p.at(p.r - lip - 2.5, -0.12, 0.9));
                        plate.line(a, z, red(5), |v| (RED..RIM).contains(&v));
                    }
                }
            }
        }
    }

    /// The bud: `k` its size (1: 124 pixels across), turned by `turn`; its mouth `mouth` pixels wide to each side.
    pub(super) fn bud(c: P2, k: f64, turn: f64, mouth: f64) -> Flower {
        let mut f = Flower {
            back: Plate::new(c),
            front: Plate::new(c),
            c,
        };
        let rings = BUD.map(|q| Ring {
            r: q.r * k,
            off: q.off + turn * (0.8 + q.up * 0.05),
            up: q.up * k,
            ..q
        });
        f.rings(&rings, 6.0 * k);
        let top = (c.0, c.1 - 8.0 * k);
        if mouth > 0.5 {
            f.back.fill(&round(top, mouth + 3.5, mouth * 0.62 + 2.5), RED + 1);
            f.back.fill(&round(top, mouth + 1.0, mouth * 0.62 + 1.0), LINE);
            f.back.fill(&round(top, mouth, mouth * 0.62), RED);
            // the lip before it
            let t = |i: i32| 0.15 + f64::from(i) / 14.0 * (PI - 0.30);
            let mut lip: Vec<P2> = (0..=14)
                .map(|i| {
                    (
                        top.0 + (mouth + 8.0 * k) * dmath::cos(t(i)),
                        top.1 + 3.0 + (mouth * 0.62 + 5.0 * k) * dmath::sin(t(i)),
                    )
                })
                .collect();
            let inner: Vec<P2> = (0..=14)
                .rev()
                .map(|i| {
                    (
                        top.0 + (mouth - 1.0) * dmath::cos(t(i)),
                        top.1 + 1.0 + mouth * 0.42 * dmath::sin(t(i)),
                    )
                })
                .collect();
            lip.extend(&inner);
            f.front.fill(&grown_poly(&lip, 1.2), LINE);
            f.front.fill(&lip, RED + 3);
            for w in inner.windows(2) {
                f.front.line(w[0], w[1], RIM + 3, |_| true);
                f.front
                    .line((w[0].0, w[0].1 + 1.0), (w[1].0, w[1].1 + 1.0), RIM + 3, |v| v >= RED);
            }
        }
        f
    }

    /// The open rose, `age` seconds after it burst; `shut` (0 to 1): how far it has shut again. `leaves`: which way whoever stands
    /// between its two leaves is (radians on the picture, up is plus).
    pub(super) fn open(c: P2, age: f64, shut: f64, leaves: f64) -> Flower {
        let mut f = Flower {
            back: Plate::new(c),
            front: Plate::new(c),
            c,
        };
        let o = |i: f64| pop((age - 0.018 * i) / 0.26) * (1.0 - shut);
        let grown = (ss(0.03, 0.17, age) + 0.10 * dmath::sin(ss(0.08, 0.36, age) * PI)) * (1.0 - shut);
        for (i, side) in [(0u64, 0.44), (1, -0.46)] {
            f.leaf(leaves + side, 146.0 * grown, i);
        }
        let rings: [Ring; 5] = std::array::from_fn(|i| {
            let (a, b) = (BUD[i], OPEN[i]);
            // (the outer ones first)
            let o = o(i as f64);
            Ring {
                r: lerp(a.r * 0.96, b.r, o),
                n: b.n,
                off: b.off - 1.1 * (1.0 - o),
                up: b.up + 9.0 * (1.0 - o.min(1.0)),
            }
        });
        f.rings(&rings, lerp(8.0, 20.0, o(4.0)));
        // the throat it sits in
        let open = o(4.0).clamp(0.0, 1.1);
        let top = (c.0, c.1 - 4.0);
        f.back.fill(&round(top, 27.0 * open, 20.0 * open), RED);
        // three small petals before whoever sits there
        for (i, (a, half)) in [(-2.35, 0.62), (-0.80, 0.62), (-1.57, 0.55)].into_iter().enumerate() {
            let p = |r: f64, k: f64, y: f64, t: f64| {
                let b = t.abs();
                let r = r * open * (1.0 - k * b * b * b);
                (
                    c.0 + r * dmath::cos(a + half * t),
                    c.1 - r * FLAT * dmath::sin(a + half * t) + y,
                )
            };
            let ts = |i: i32| f64::from(i) / 10.0 - 1.0;
            let outer: Vec<P2> = (0..=20).map(|i| p(45.0, 0.16, 0.0, ts(i))).collect();
            let inner: Vec<P2> = (0..=20).rev().map(|i| p(27.5, 0.0, -3.0, ts(i))).collect();
            let mut all = outer.clone();
            all.extend(&inner);
            let t = RED + if i == 2 { 4 } else { 3 };
            f.front.fill(&grown_poly(&all, 1.3), LINE);
            f.front.fill(&all, t);
            // darker where it goes under
            let low: Vec<P2> = (0..=20)
                .map(|i| p(45.0, 0.16, 0.0, ts(i)))
                .chain((0..=20).rev().map(|i| p(38.0, 0.10, 0.0, ts(i))))
                .collect();
            f.front.fill(&low, t - 1);
            // its gold edge is the one toward the ball
            for w in inner.windows(2) {
                for y in [0.0, 1.0] {
                    f.front
                        .line((w[0].0, w[0].1 + y), (w[1].0, w[1].1 + y), RIM + 3, |v| v != NOTHING);
                }
            }
        }
        f
    }

    /// A leaf toward `a`, `long` pixels from the middle of the rose.
    fn leaf(&mut self, a: f64, long: f64, n: u64) {
        if long < 20.0 {
            return;
        }
        let (co, si) = (dmath::cos(a), -dmath::sin(a) * FLAT);
        let from = 0.42 * long;
        let c = self.c;
        // along it, and across
        let at = |u: f64, v: f64| {
            let r = lerp(from, long, u);
            (c.0 + r * co - v * si * 1.1, c.1 + r * si + v * co * 0.9)
        };
        let wide = |u: f64| 0.27 * (long - from) * dmath::sin(PI * dmath::exp(0.72 * dmath::ln(u.max(1e-6)))) * 1.25;
        const N: i32 = 22;
        let side = |s: f64, less: f64| -> Vec<P2> {
            (0..=N)
                .map(|i| {
                    let u = f64::from(i) / f64::from(N);
                    // (a saw's edge)
                    let tooth = if i % 3 == 2 && u < 0.92 { 2.6 } else { 0.0 };
                    at(u, s * (wide(u) + tooth - less).max(0.0))
                })
                .collect()
        };
        let whole = |less: f64| {
            let mut p = side(1.0, less);
            p.extend(side(-1.0, less).into_iter().rev());
            p
        };
        self.back.shade(&whole(0.0), (3.0, 5.0));
        self.back.fill(&grown_poly(&whole(0.0), 1.4), LINE);
        self.back.fill(&whole(0.0), GREEN + 2);
        // one half in the light, the other not
        let lit = if si * 0.6 + co * 0.8 > 0.0 { -1.0 } else { 1.0 };
        let mut half = side(lit, 1.5);
        half.extend((0..=N).rev().map(|i| at(f64::from(i) / f64::from(N), 0.0)));
        self.back.fill(&half, GREEN + 3);
        self.back.line(at(0.0, 0.0), at(0.97, 0.0), GREEN + 1, |v| v >= GREEN);
        for i in 1..6 {
            let u = 0.12 + 0.15 * f64::from(i);
            for s in [-1.0, 1.0] {
                let v = s * wide(u + 0.10) * 0.78;
                self.back.line(at(u, 0.0), at(u + 0.12, v), GREEN + 1, |v| v >= GREEN);
            }
        }
        // a glint
        let u = 0.45 + 0.1 * rnd(41, n);
        self.back.line(
            at(u, lit * wide(u) * 0.55),
            at(u + 0.14, lit * wide(u + 0.14) * 0.5),
            GREEN + 4,
            |v| v == GREEN + 3,
        );
    }

    /// Behind whoever sits in it, and before.
    pub(super) fn draw(&self, arr: &mut Img<f32>, front: bool) {
        if front { &self.front } else { &self.back }.lay(arr, |_, _| true);
    }

    /// Only where `on` says.
    pub(super) fn draw_on(&self, arr: &mut Img<f32>, on: impl Fn(i64, i64) -> bool) {
        self.back.lay(arr, on);
    }

    /// How large it is on the picture, without its leaves.
    #[cfg(test)]
    fn size(&self) -> (i64, i64) {
        let on = |i: usize| (RED..GREEN).contains(&self.back.px[i]);
        let xs: Vec<i64> = (0..self.back.px.len())
            .filter(|&i| on(i))
            .map(|i| i as i64 % Plate::W)
            .collect();
        let ys: Vec<i64> = (0..self.back.px.len())
            .filter(|&i| on(i))
            .map(|i| i as i64 / Plate::W)
            .collect();
        let far = |v: &[i64]| v.iter().max().unwrap_or(&0) - v.iter().min().unwrap_or(&0) + 1;
        (far(&xs), far(&ys))
    }
}

/// An oval as a polygon.
fn round(c: P2, rx: f64, ry: f64) -> Vec<P2> {
    (0..28)
        .map(|i| {
            let a = TAU * f64::from(i) / 28.0;
            (c.0 + rx * dmath::cos(a), c.1 + ry * dmath::sin(a))
        })
        .collect()
}

/// A polygon pushed `by` pixels outward at every corner.
fn grown_poly(pts: &[P2], by: f64) -> Vec<P2> {
    let n = pts.len();
    // (which way round it goes)
    let area: f64 = (0..n)
        .map(|i| {
            let (p, q) = (pts[i], pts[(i + 1) % n]);
            p.0 * q.1 - q.0 * p.1
        })
        .sum();
    let s = if area > 0.0 { 1.0 } else { -1.0 };
    (0..n)
        .map(|i| {
            let (a, p, b) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let d = (b.0 - a.0, b.1 - a.1);
            let l = dmath::hypot(d.0, d.1).max(1e-6);
            (p.0 + s * d.1 / l * by, p.1 - s * d.0 / l * by)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rose_is_as_large_as_it_was_drawn() {
        let (w, h) = Flower::open((180.0, 300.0), 1.0, 0.0, 2.8).size();
        assert!((228..=246).contains(&w), "{w}");
        assert!((178..=206).contains(&h), "{h}");
        let (w, _) = Flower::bud((180.0, 300.0), 1.0, 0.0, 15.0).size();
        assert!((112..=136).contains(&w), "{w}");
        // and shut again it is a bud's size
        let (w, _) = Flower::open((180.0, 300.0), 1.0, 1.0, 2.8).size();
        assert!((108..=136).contains(&w), "{w}");
    }
}
