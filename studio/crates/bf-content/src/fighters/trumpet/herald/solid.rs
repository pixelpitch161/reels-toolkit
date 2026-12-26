//! The solid things of the Royal Treatment, for the painter of solids ([`super::mesh`]): the herald's trumpet with its banner,
//! rods, carpets rolled up and lifted, the sword, the cushion, the guards, the crown. Everything is in world units: x to the
//! right, y up, z toward the camera.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;

use super::mesh::{Kind, Mesh, add, cross, dot, len, lerp, mul, sub, unit};
use super::tints::*;

pub(super) const UP: V3 = [0.0, 1.0, 0.0];

/// Two ways at right angles to `d` and to each other.
fn sides(d: V3) -> (V3, V3) {
    let a = if d[1].abs() < 0.95 { UP } else { [0.0, 0.0, 1.0] };
    let s = unit(cross(a, d));
    (s, cross(d, s))
}

/// A body turned on the axis from `a` to `b`: its rows (how far along, 0 to 1, and how thick) and the colour of side `k` between
/// row `i` and the next.
#[allow(clippy::too_many_arguments)]
pub(super) fn turned(
    m: &mut Mesh,
    a: V3,
    b: V3,
    rows: &[(f64, f64)],
    n: usize,
    turn: f64,
    kind: Kind,
    col: impl Fn(usize, usize) -> V3,
) {
    let d = unit(sub(b, a));
    let (s, w) = sides(d);
    let ring = |(t, r): (f64, f64)| -> Vec<V3> {
        (0..n)
            .map(|k| {
                let q = turn + TAU * (k as f64 + 0.5) / n as f64;
                add(lerp(a, b, t), add(mul(s, r * dmath::cos(q)), mul(w, r * dmath::sin(q))))
            })
            .collect()
    };
    let rings: Vec<Vec<V3>> = rows.iter().map(|&q| ring(q)).collect();
    for (i, w) in rings.windows(2).enumerate() {
        for k in 0..n {
            let j = (k + 1) % n;
            m.face(&[w[0][k], w[0][j], w[1][j], w[1][k]], col(i, k), kind, true);
        }
    }
}

/// A flat round end at `c`, facing `d`.
pub(super) fn disc(m: &mut Mesh, c: V3, d: V3, r: f64, n: usize, col: V3, kind: Kind) {
    let (s, w) = sides(unit(d));
    let p: Vec<V3> = (0..n)
        .map(|k| {
            let q = TAU * (k as f64 + 0.5) / n as f64;
            add(c, add(mul(s, r * dmath::cos(q)), mul(w, r * dmath::sin(q))))
        })
        .collect();
    m.face(&p, col, kind, true);
}

/// A rod from `a` to `b`.
pub(super) fn rod(m: &mut Mesh, a: V3, b: V3, r: f64, col: V3) {
    if len(sub(b, a)) > 0.02 {
        turned(m, a, b, &[(0.0, r), (1.0, r)], 8, 0.0, Kind::Gloss, |_, _| col);
    }
}

/// A little ball.
pub(super) fn bead(m: &mut Mesh, c: V3, r: f64, col: V3) {
    let (a, b) = (add(c, [0.0, -r, 0.0]), add(c, [0.0, r, 0.0]));
    let rows: Vec<(f64, f64)> = (0..=6)
        .map(|i| {
            let q = PI * f64::from(i) / 6.0;
            (0.5 - 0.5 * dmath::cos(q), r * dmath::sin(q))
        })
        .collect();
    turned(m, a, b, &rows, 8, 0.0, Kind::Gloss, |_, _| col);
}

// ------------------------------------------------------------------ the herald's trumpet

/// A long straight trumpet from its mouthpiece at `a` to its bell at `b`, `k` times as thick as the herald's.
pub(super) fn trumpet(m: &mut Mesh, a: V3, b: V3, k: f64) {
    const ROWS: [(f64, f64); 14] = [
        (0.0, 0.07),
        (0.035, 0.07),
        (0.05, 0.035),
        (0.10, 0.05),
        (0.30, 0.055),
        (0.305, 0.1),
        (0.345, 0.1),
        (0.35, 0.058),
        (0.74, 0.066),
        (0.82, 0.095),
        (0.90, 0.16),
        (0.955, 0.24),
        (0.99, 0.33),
        (1.0, 0.34),
    ];
    let rows = ROWS.map(|(t, r)| (t, r * k));
    turned(m, a, b, &rows, 10, 0.0, Kind::Gloss, |i, _| match i {
        5 | 6 => GLINT,
        12 => GLINT,
        _ => GOLD,
    });
    // into the bell
    let d = unit(sub(b, a));
    disc(m, lerp(a, b, 0.985), d, 0.29 * k, 10, [150.0, 74.0, 22.0], Kind::Flat);
}

/// The banner that hangs from the trumpet between `a` and `b`: `drop` long, its hem pushed by `swing`, in the wind at `ph`.
pub(super) fn banner(m: &mut Mesh, a: V3, b: V3, drop: f64, swing: V3, ph: f64) {
    const N: usize = 7;
    let along = unit(sub(b, a));
    let across = unit(cross(along, UP));
    // the place u along it (0 to 1) and v down it (0 to 1)
    let at = |u: f64, v: f64| -> V3 {
        let w = 0.09 * v * dmath::sin(6.3 * u + ph);
        let q = add(lerp(a, b, u), mul(swing, v * v));
        let q = add(q, add(mul(across, w), mul(along, 0.4 * w)));
        [q[0], (q[1] - drop * v).max(0.03), q[2]]
    };
    let bands = [(0.0, 0.74, WHITE), (0.74, 0.81, GOLD), (0.81, 1.0, RED)];
    for i in 0..N {
        let (u0, u1) = (i as f64 / N as f64, (i + 1) as f64 / N as f64);
        for (v0, v1, col) in bands {
            m.face(
                &[at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)],
                col,
                Kind::Matte,
                true,
            );
        }
    }
    // the crown on it, on both sides
    for s in [0.02, -0.02] {
        let q = |x: f64, y: f64| add(at(0.5 + 0.30 * x, 0.40 + 0.22 * y), mul(across, s));
        m.face(
            &[q(-1.0, 1.0), q(1.0, 1.0), q(1.0, 0.2), q(-1.0, 0.2)],
            RED,
            Kind::Flat,
            true,
        );
        for x in [-0.72, 0.0, 0.72] {
            let top = if x == 0.0 { -1.0 } else { -0.75 };
            m.face(&[q(x - 0.3, 0.24), q(x + 0.3, 0.24), q(x, top)], RED, Kind::Flat, true);
        }
    }
}

// ------------------------------------------------------------------ carpets

/// Where a carpet's gold edges lie, from its middle to its edge.
pub(super) const EDGE: (f64, f64) = (0.72, 0.9);
/// How far apart the diamonds down its middle are.
pub(super) const DIAMOND: f64 = 0.62;

/// A carpet rolled up: its middle, the way of its axis, how thick, half how wide, how far it has rolled (radians).
pub(super) fn roll(m: &mut Mesh, c: V3, axis: V3, r: f64, half: f64, turn: f64) {
    let axis = unit(axis);
    let (a, b) = (sub(c, mul(axis, half)), add(c, mul(axis, half)));
    let v = |v: f64| 0.5 + 0.5 * v;
    let rows = [
        (0.0, 0.94 * r),
        (v(-0.97), r),
        (v(-EDGE.1), r),
        (v(-EDGE.0), r),
        (v(-0.2), r),
        (v(0.2), r),
        (v(EDGE.0), r),
        (v(EDGE.1), r),
        (v(0.97), r),
        (1.0, 0.94 * r),
    ];
    turned(m, a, b, &rows, 12, turn, Kind::Matte, |i, k| match i {
        2 | 6 => GOLD,
        4 if k % 4 == 0 => DRED,
        // (the edge it is rolled up to)
        3..=5 if k == 1 => DRED,
        _ => RED,
    });
    let (s, w) = sides(axis);
    for (e, d) in [(a, -1.0), (b, 1.0)] {
        disc(m, e, axis, 0.94 * r, 12, WHITE, Kind::Matte);
        // the spiral
        let n = 22;
        let at = |i: usize, wide: f64| {
            let u = i as f64 / n as f64;
            let q = turn + d * 2.3 * TAU * u;
            let rr = r * (0.12 + 0.74 * u) + wide;
            add(
                add(e, mul(axis, 0.012 * d)),
                add(mul(s, rr * dmath::cos(q)), mul(w, rr * dmath::sin(q))),
            )
        };
        let h = 0.055 * r + 0.008;
        for i in 0..n {
            m.face(
                &[at(i, -h), at(i + 1, -h), at(i + 1, h), at(i, h)],
                RED,
                Kind::Flat,
                true,
            );
        }
    }
}

/// A carpet that does not lie flat: `at` is the place `s` along it and `v` across it (-1 to 1); from `s0` to `s1`; its pattern
/// begins `ph` further.
pub(super) fn runner(m: &mut Mesh, s0: f64, s1: f64, ph: f64, step: f64, at: impl Fn(f64, f64) -> V3) {
    if s1 - s0 < 0.03 {
        return;
    }
    let n = ((s1 - s0) / step).ceil().max(1.0) as usize;
    let cols = [
        (-1.0, -EDGE.1),
        (-EDGE.1, -EDGE.0),
        (-EDGE.0, -0.22),
        (-0.22, 0.22),
        (0.22, EDGE.0),
        (EDGE.0, EDGE.1),
        (EDGE.1, 1.0),
    ];
    for i in 0..n {
        let (a, b) = (
            s0 + (s1 - s0) * i as f64 / n as f64,
            s0 + (s1 - s0) * (i + 1) as f64 / n as f64,
        );
        let mid = (0.5 * (a + b) + ph).rem_euclid(DIAMOND) / DIAMOND;
        for (j, &(v0, v1)) in cols.iter().enumerate() {
            let col = match j {
                1 | 5 => GOLD,
                3 if (mid - 0.5).abs() < 0.22 => DRED,
                _ => RED,
            };
            m.face(&[at(a, v0), at(b, v0), at(b, v1), at(a, v1)], col, Kind::Matte, true);
        }
    }
}

/// Somebody is rolled up in it: a sleeve that stands at `c`, `tall` high, turned by `turn`, leaning to `lean`.
pub(super) fn sleeve(m: &mut Mesh, c: V3, r: f64, tall: f64, turn: f64, lean: V3) {
    let top = add(add(c, [0.0, tall, 0.0]), lean);
    let rows = [
        (0.0, 0.97 * r),
        (0.05, r),
        (0.14, r),
        (0.40, 1.01 * r),
        (0.62, 1.01 * r),
        (0.86, r),
        (0.95, r),
        (1.0, 0.98 * r),
    ];
    turned(m, c, top, &rows, 16, turn, Kind::Matte, |i, k| match i {
        // (it stands upright: the light is hard on it)
        1 | 5 => [420.0, 330.0, 90.0],
        3 if k % 4 == 0 => DRED,
        _ => [300.0, 34.0, 60.0],
    });
    // the end of the carpet, not quite tucked in
    let (s, w) = sides(unit(sub(top, c)));
    let q = |a: f64, r: f64, h: f64| {
        add(
            lerp(c, top, h),
            add(mul(s, r * dmath::cos(a)), mul(w, r * dmath::sin(a))),
        )
    };
    for (h0, h1, col) in [
        (0.02, 0.05, RED),
        (0.05, 0.14, GOLD),
        (0.14, 0.86, RED),
        (0.86, 0.95, GOLD),
        (0.95, 0.99, RED),
    ] {
        let col = mul(col, 1.3);
        let a = turn + 0.6;
        m.face(
            &[
                q(a, r, h0),
                q(a + 0.42, 1.2 * r, h0),
                q(a + 0.42, 1.2 * r, h1),
                q(a, r, h1),
            ],
            col,
            Kind::Matte,
            true,
        );
    }
}

// ------------------------------------------------------------------ the sword and the cushion

/// The sword, from its pommel at `g` to its tip at `t`; its flat looks along `flat`.
pub(super) fn sword(m: &mut Mesh, g: V3, t: V3, flat: V3) {
    const HALF: f64 = 0.23;
    const HILT: f64 = 0.8;
    let d = unit(sub(t, g));
    let n = unit(sub(flat, mul(d, dot(flat, d))));
    let v = cross(n, d);
    let guard = add(g, mul(d, HILT));
    let neck = sub(t, mul(d, 0.42));
    let at = |p: V3, x: f64, h: f64| add(p, add(mul(v, x), mul(n, h)));
    for s in [1.0, -1.0] {
        // (one side of its ridge is light, the other dark)
        for (h, x, col) in [(s, 1.0, [246.0, 250.0, 255.0]), (s, -1.0, [168.0, 184.0, 214.0])] {
            let w = x * HALF;
            let r = 0.05 * h;
            m.face(
                &[at(guard, 0.0, r), at(neck, 0.0, r), at(neck, w, 0.0), at(guard, w, 0.0)],
                col,
                Kind::Flat,
                true,
            );
            m.face(&[at(neck, 0.0, r), t, at(neck, w, 0.0)], col, Kind::Flat, true);
        }
    }
    turned(
        m,
        add(g, mul(d, 0.08)),
        guard,
        &[
            (0.0, 0.085),
            (0.25, 0.1),
            (0.33, 0.085),
            (0.6, 0.1),
            (0.68, 0.085),
            (1.0, 0.09),
        ],
        8,
        0.0,
        Kind::Matte,
        |i, _| if i % 2 == 1 { GOLD } else { DRED },
    );
    rod(m, at(guard, -0.56, 0.0), at(guard, 0.56, 0.0), 0.1, GOLD);
    for p in [at(guard, -0.6, 0.0), at(guard, 0.6, 0.0), g] {
        bead(m, p, 0.14, GOLD);
    }
    for s in [1.0, -1.0] {
        bead(m, at(guard, 0.0, 0.1 * s), 0.09, SAPPHIRE);
    }
}

/// The kneeling cushion with its middle at `c` on the floor: `k` its size, `puff` how full it is (1: nobody sits on it).
pub(super) fn cushion(m: &mut Mesh, c: V3, k: f64, puff: f64) {
    const N: usize = 28;
    let edge = |q: f64| -> f64 {
        // a square with soft sides and pointed corners
        let (co, si) = (dmath::cos(q).abs(), dmath::sin(q).abs());
        let square = 1.0 / dmath::pow(co.max(si), 0.62);
        let tip = dmath::pow((2.0 * co * si).max(0.0), 6.0);
        k * 0.94 * (square + 0.1 * tip)
    };
    let ring = |x: f64, h: f64| -> Vec<V3> {
        (0..N)
            .map(|i| {
                let q = TAU * i as f64 / N as f64;
                let r = x * edge(q);
                add(c, [r * dmath::cos(q), h, r * dmath::sin(q)])
            })
            .collect()
    };
    let h = 0.12 + 0.22 * puff;
    let rows = [
        (0.92, 0.02, DRED),
        (0.99, 0.42 * h, GOLD),
        (0.99, 0.58 * h, RED),
        (0.9, 0.84 * h, LRED),
        (0.72, h, RED),
        (0.4, 0.96 * h, RED),
        (0.02, 0.88 * h, RED),
    ];
    for w in rows.windows(2) {
        let (a, b) = (ring(w[0].0, w[0].1), ring(w[1].0, w[1].1));
        for i in 0..N {
            let j = (i + 1) % N;
            m.face(&[a[i], a[j], b[j], b[i]], w[0].2, Kind::Matte, true);
        }
    }
    for i in 0..4 {
        let q = TAU * (f64::from(i) + 0.5) / 4.0;
        let r = edge(q);
        let at = |r: f64, y: f64| add(c, [r * dmath::cos(q), y, r * dmath::sin(q)]);
        bead(m, at(r + 0.06, 0.5 * h), 0.09, GOLD);
        turned(
            m,
            at(r + 0.1, 0.5 * h),
            at(r + 0.36, 0.05),
            &[(0.0, 0.05), (1.0, 0.12)],
            6,
            0.0,
            Kind::Matte,
            |_, k| if k % 2 == 0 { GOLD } else { BRASS },
        );
    }
}

// ------------------------------------------------------------------ the guards

/// One of the guards: where it stands, which way it looks, how high it hops, how it holds its trumpet (radians over the
/// level), how far its hat has jumped, its size.
#[derive(Clone, Copy, Debug)]
pub(super) struct Guardsman {
    pub(super) at: V3,
    pub(super) face: V3,
    pub(super) hop: f64,
    pub(super) pitch: f64,
    pub(super) hat: f64,
    pub(super) k: f64,
}

pub(super) fn guardsman(m: &mut Mesh, g: &Guardsman) {
    let k = g.k;
    let base = add(g.at, [0.0, g.hop, 0.0]);
    let up = |h: f64| add(base, [0.0, h * k, 0.0]);
    let coat = [224.0, 30.0, 48.0];
    turned(
        m,
        up(0.0),
        up(1.0),
        &[
            (0.0, 0.25 * k),
            (0.12, 0.27 * k),
            (0.18, 0.36 * k),
            (0.27, 0.36 * k),
            (0.8, 0.31 * k),
            (0.87, 0.25 * k),
            (0.88, 0.22 * k),
            (1.0, 0.22 * k),
        ],
        12,
        0.0,
        Kind::Matte,
        |i, _| match i {
            0 | 1 => [46.0, 34.0, 60.0],
            2 | 5 => GOLD,
            3 | 4 => coat,
            // its face, as much as the hat leaves of it
            _ => [250.0, 196.0, 160.0],
        },
    );
    // the white belt across it, on the side we see
    m.tube(
        &[
            add(up(0.8), [-0.17 * k, 0.0, 0.27 * k]),
            add(up(0.54), [0.0, 0.0, 0.37 * k]),
            add(up(0.28), [0.2 * k, 0.0, 0.33 * k]),
        ],
        0.05 * k,
        WHITE,
        Kind::Flat,
        5,
    );
    // the bearskin, and its strap
    let hat = |h: f64| up(1.0 + g.hat + h);
    turned(
        m,
        hat(0.0),
        hat(0.74),
        &[
            (0.0, 0.25 * k),
            (0.08, 0.31 * k),
            (0.3, 0.33 * k),
            (0.66, 0.31 * k),
            (0.88, 0.22 * k),
            (1.0, 0.08 * k),
        ],
        12,
        0.0,
        Kind::Matte,
        |i, s| match i {
            0 => GOLD,
            _ if s % 4 == 1 => SHEEN,
            _ => FUR,
        },
    );
    // its trumpet, and the glove on it
    let dir = add(mul(g.face, dmath::cos(g.pitch)), [0.0, dmath::sin(g.pitch), 0.0]);
    let hand = add(up(0.74), mul(g.face, 0.3 * k));
    let tip = add(hand, mul(dir, 1.18 * k));
    trumpet(m, hand, tip, 0.8 * k);
    bead(m, add(hand, mul(dir, 0.2 * k)), 0.13 * k, WHITE);
}

// ------------------------------------------------------------------ the crown

/// Where the crown is and how it lies: its middle on the ground it stands on, its own up, how far it is turned about that; its inner
/// radius; how tall it is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Crown {
    pub(super) at: V3,
    pub(super) up: V3,
    pub(super) turn: f64,
    pub(super) r: f64,
    pub(super) tall: f64,
}

/// How many points it has.
pub(super) const POINTS: usize = 8;

pub(super) fn crown(m: &mut Mesh, c: &Crown) {
    const EACH: usize = 4;
    let n = POINTS * EACH;
    let up = unit(c.up);
    let (s, w) = sides(up);
    let at = |i: f64, r: f64, h: f64| -> V3 {
        let q = c.turn + TAU * i / n as f64;
        add(
            add(c.at, mul(up, h)),
            add(mul(s, r * dmath::cos(q)), mul(w, r * dmath::sin(q))),
        )
    };
    let (band, foot) = (0.42 * c.tall, 0.16 * c.tall);
    // how high its edge is there: eight points
    let edge = |i: usize| -> f64 {
        let u = (i % EACH) as f64 / EACH as f64;
        let k = 1.0 - 2.0 * (u - 0.5).abs();
        band + (c.tall - band) * dmath::pow(k, 1.1)
    };
    let thick = (0.055 * c.r).max(0.03);
    let (outer, inner) = (c.r + thick, c.r);
    let wide = |h: f64| 1.0 + 0.07 * h / c.tall;
    for i in 0..n {
        let j = i + 1;
        let (a, b) = (i as f64, j as f64);
        let (h0, h1) = (edge(i), edge(j));
        // gold is bright from every side: it has three tones of its own, by the way each side looks
        let out = {
            let q = c.turn + TAU * (a + 0.5) / n as f64;
            add(mul(s, dmath::cos(q)), mul(w, dmath::sin(q)))
        };
        let lamp = dot(out, unit([-0.62, 0.5, 0.6]));
        let col = if lamp > 0.55 {
            GLINT
        } else if lamp > -0.15 {
            GOLD
        } else {
            [240.0, 166.0, 36.0]
        };
        let inside = if lamp < -0.35 {
            [232.0, 152.0, 34.0]
        } else {
            [196.0, 116.0, 24.0]
        };
        let two = Kind::Flat;
        m.face(
            &[
                at(a, outer, foot),
                at(a, outer * wide(h0), h0),
                at(b, outer * wide(h1), h1),
                at(b, outer, foot),
            ],
            col,
            two,
            true,
        );
        // its lining
        m.face(
            &[
                at(a, inner, 0.02),
                at(a, inner * wide(band), band),
                at(b, inner * wide(band), band),
                at(b, inner, 0.02),
            ],
            DRED,
            Kind::Flat,
            true,
        );
        m.face(
            &[
                at(a, inner * wide(band), band),
                at(a, inner * wide(h0), h0),
                at(b, inner * wide(h1), h1),
                at(b, inner * wide(band), band),
            ],
            inside,
            Kind::Flat,
            true,
        );
        // the fur round its foot
        let fur = if i % 4 == 1 { INK } else { WHITE };
        let f = outer + 0.6 * thick;
        m.face(
            &[at(a, f, 0.0), at(a, f, foot), at(b, f, foot), at(b, f, 0.0)],
            fur,
            Kind::Flat,
            true,
        );
        m.face(
            &[at(a, f, foot), at(a, outer, foot), at(b, outer, foot), at(b, f, foot)],
            WHITE,
            Kind::Flat,
            true,
        );
        // a gold band over it
        let (g0, g1) = (band - 0.03 * c.tall, band + 0.03 * c.tall);
        let g = outer * wide(band) + 0.3 * thick;
        m.face(
            &[at(a, g, g0), at(a, g, g1), at(b, g, g1), at(b, g, g0)],
            BRASS,
            Kind::Flat,
            true,
        );
    }
    for k in 0..POINTS {
        let mid = (k * EACH) as f64 + 0.5 * EACH as f64;
        bead(
            m,
            at(mid, outer * wide(c.tall), c.tall + 0.05),
            0.09 * dmath::pow(c.r, 0.6) + 0.03,
            PEARL,
        );
        // a jewel under every point
        let q = 0.5 * (band + foot);
        let (x, y) = (0.85, 0.30 * (band - foot) + 0.03);
        let r = outer + 0.8 * thick;
        m.face(
            &[
                at(mid - x, r, q),
                at(mid, r, q + y),
                at(mid + x, r, q),
                at(mid, r, q - y),
            ],
            if k % 2 == 0 { RUBY } else { SAPPHIRE },
            Kind::Flat,
            true,
        );
    }
}
