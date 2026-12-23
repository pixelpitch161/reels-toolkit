//! The brushes the goose, its flock and its loot are drawn with, on [`Canvas`]: hard pixels, one-pixel outlines, a few
//! flat tones. Every shape is one piece: its outline goes round the whole of it, and the light falls across the whole
//! of it, however many joints it has.

use bf_core::dmath;

use crate::fighters::sarrusophone::canvas::{Canvas, Rgb, mix};

/// A point in frame pixels, y down.
pub(super) type P2 = (f64, f64);

/// The feathers' three whites, the orange of the beak, the feet and the strap (lit, mid, shade), the outline.
const WHITE: [Rgb; 3] = [[255, 253, 246], [228, 228, 236], [172, 172, 196]];
const ORANGE: [Rgb; 3] = [[255, 160, 64], [230, 110, 30], [130, 56, 12]];
pub(super) const OUT: Rgb = [40, 30, 44];

/// The goose's colours at a moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ink {
    pub white: [Rgb; 3],
    pub orange: [Rgb; 3],
    pub mouth: [Rgb; 2],
    pub brass: Rgb,
    pub out: Rgb,
}

impl Ink {
    /// The colours, `flash` of the way to white (it was hit).
    pub fn new(flash: f64) -> Ink {
        let f = |c: Rgb| mix(c, [255; 3], flash);
        Ink {
            white: WHITE.map(f),
            orange: ORANGE.map(f),
            mouth: [f([122, 28, 40]), f([232, 118, 118])],
            brass: f([255, 214, 110]),
            out: f(OUT),
        }
    }
}

/// `v` turned `a` radians to the left on the frame (y down).
pub(super) fn turned(v: P2, a: f64) -> P2 {
    let (c, s) = (dmath::cos(a), dmath::sin(a));
    (v.0 * c + v.1 * s, v.1 * c - v.0 * s)
}

/// The frame direction of the angle `a` (0 right, a quarter turn up).
pub(super) fn dir(a: f64) -> P2 {
    (dmath::cos(a), -dmath::sin(a))
}

pub(super) fn add(a: P2, b: P2) -> P2 {
    (a.0 + b.0, a.1 + b.1)
}

pub(super) fn sub(a: P2, b: P2) -> P2 {
    (a.0 - b.0, a.1 - b.1)
}

pub(super) fn mul(a: P2, k: f64) -> P2 {
    (a.0 * k, a.1 * k)
}

pub(super) fn len(a: P2) -> f64 {
    (a.0 * a.0 + a.1 * a.1).sqrt()
}

/// `u` of the way from `a` to `b`.
pub(super) fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

/// 0 below `a`, 1 above `b`, soft at both ends.
pub(super) fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// The curve through four points of a cubic, `u` 0 to 1.
pub(super) fn cubic(p: [P2; 4], u: f64) -> P2 {
    let v = 1.0 - u;
    let w = [v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u];
    let f = |g: fn(P2) -> f64| (0..4).map(|i| w[i] * g(p[i])).sum::<f64>();
    (f(|q| q.0), f(|q| q.1))
}

/// The pixels (inclusive) round the points, `m` more each way, that are on the canvas.
fn span(cv: &Canvas, p: &[P2], m: f64) -> (i32, i32, i32, i32) {
    let f = |g: fn(f64, f64) -> f64, i: f64, y: bool| p.iter().map(|q| if y { q.1 } else { q.0 }).fold(i, g);
    let lo = |v: f64, a: i32| (v - m).floor().clamp(f64::from(a), 1e6) as i32;
    let hi = |v: f64, b: i32| (v + m).ceil().clamp(-1e6, f64::from(b)) as i32;
    (
        lo(f(f64::min, f64::INFINITY, false), cv.x0),
        hi(f(f64::max, f64::NEG_INFINITY, false), cv.x0 + cv.w - 1),
        lo(f(f64::min, f64::INFINITY, true), cv.y0),
        hi(f(f64::max, f64::NEG_INFINITY, true), cv.y0 + cv.h - 1),
    )
}

/// A soft tube along `pts`, `rad` thick at each of them. Where it crosses itself the later part lies over the earlier
/// one. `paint` gives a pixel's colour from how far along it is (px from the start), how much of the light it gets
/// (-1 to 1, from the upper left) and the colour that light makes; `edge` says whether an outline pixel is drawn.
pub(super) fn tube(
    cv: &mut Canvas,
    pts: &[P2],
    rad: &[f64],
    tone: [Rgb; 3],
    out: Rgb,
    paint: impl Fn(f64, Rgb) -> Rgb,
    edge: impl Fn(&Canvas, i32, i32) -> bool,
) {
    let n = pts.len().min(rad.len());
    if n < 2 {
        return;
    }
    let thick = rad.iter().copied().fold(0.0, f64::max);
    let mut at = vec![0.0; n];
    for i in 1..n {
        at[i] = at[i - 1] + len(sub(pts[i], pts[i - 1]));
    }
    // parts of it closer together than this along the tube are neighbours, not a crossing
    let near = 3.2 * thick + 2.0;
    let (xa, xb, ya, yb) = span(cv, &pts[..n], thick + 2.0);
    let mut hit: Vec<(f64, f64, f64)> = Vec::with_capacity(n);
    for y in ya..=yb {
        for x in xa..=xb {
            let p = (f64::from(x) + 0.5, f64::from(y) + 0.5);
            let (mut inside, mut rim) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
            hit.clear();
            for i in 0..n - 1 {
                let (a, d) = (pts[i], sub(pts[i + 1], pts[i]));
                let l2 = d.0 * d.0 + d.1 * d.1 + 1e-9;
                let t = (((p.0 - a.0) * d.0 + (p.1 - a.1) * d.1) / l2).clamp(0.0, 1.0);
                let r = lerp(rad[i], rad[i + 1], t);
                let o = (p.0 - a.0 - t * d.0, p.1 - a.1 - t * d.1);
                let e = len(o);
                if e > r + 1.0 {
                    continue;
                }
                let s = lerp(at[i], at[i + 1], t);
                if e <= r {
                    inside = inside.max(s);
                    hit.push((s, e / r.max(0.5), -(o.0 * 0.6 + o.1 * 0.8) / r.max(0.5)));
                } else {
                    rim = rim.max(s);
                }
            }
            if inside.is_finite() && rim - inside < near {
                let best = hit
                    .iter()
                    .filter(|h| inside - h.0 < near)
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some(&(s, _, v)) = best {
                    let c = if v > 0.30 {
                        tone[0]
                    } else if v < -0.48 {
                        tone[2]
                    } else {
                        tone[1]
                    };
                    cv.put(x, y, paint(s, c));
                }
            } else if (rim.is_finite() || inside.is_finite()) && edge(cv, x, y) {
                cv.put(x, y, out);
            }
        }
    }
}

/// [`tube`] in its plain tones, outlined all round.
pub(super) fn rod(cv: &mut Canvas, pts: &[P2], rad: &[f64], tone: [Rgb; 3], out: Rgb) {
    tube(cv, pts, rad, tone, out, |_, c| c, |_, _, _| true);
}

/// Fills the polygon `p` with `paint` of each pixel's middle; with `out`, a one-pixel outline round it wherever `edge`
/// says so of the pixel's middle.
pub(super) fn shape(cv: &mut Canvas, p: &[P2], paint: impl Fn(P2) -> Rgb, out: Option<Rgb>, edge: impl Fn(P2) -> bool) {
    if p.len() < 3 {
        return;
    }
    let (xa, xb, ya, yb) = span(cv, p, 2.0);
    for y in ya..=yb {
        for x in xa..=xb {
            let q = (f64::from(x) + 0.5, f64::from(y) + 0.5);
            let mut inside = false;
            let mut d2 = f64::INFINITY;
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                if (a.1 > q.1) != (b.1 > q.1) && q.0 < (b.0 - a.0) * (q.1 - a.1) / (b.1 - a.1) + a.0 {
                    inside = !inside;
                }
                let d = sub(b, a);
                let t = (((q.0 - a.0) * d.0 + (q.1 - a.1) * d.1) / (d.0 * d.0 + d.1 * d.1 + 1e-9)).clamp(0.0, 1.0);
                let e = (q.0 - a.0 - t * d.0, q.1 - a.1 - t * d.1);
                d2 = d2.min(e.0 * e.0 + e.1 * e.1);
            }
            if inside || d2 <= 0.12 {
                cv.put(x, y, paint(q));
            } else if let Some(o) = out
                && d2 <= 1.82
                && edge(q)
            {
                cv.put(x, y, o);
            }
        }
    }
}

/// [`shape`] in one colour.
pub(super) fn flat(cv: &mut Canvas, p: &[P2], col: Rgb, out: Option<Rgb>) {
    shape(cv, p, |_| col, out, |_| true);
}

/// The outline of all the points (the smallest polygon without dents round them).
pub(super) fn hull(p: &[P2]) -> Vec<P2> {
    let mut p = p.to_vec();
    p.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let turn = |o: P2, a: P2, b: P2| (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0);
    let mut out: Vec<P2> = Vec::with_capacity(p.len() * 2);
    for _ in 0..2 {
        let from = out.len();
        for &q in &p {
            while out.len() >= from + 2 && turn(out[out.len() - 2], out[out.len() - 1], q) <= 1e-9 {
                out.pop();
            }
            out.push(q);
        }
        out.pop();
        p.reverse();
    }
    out
}

/// A number from 0 to 1 that only depends on `seed` and `n`.
pub(super) fn dice(seed: u64, n: u64) -> f64 {
    let mut z = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(n.wrapping_add(1).wrapping_mul(0xD1B5_4A32_D192_ED03));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}
