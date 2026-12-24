//! The second form's drawing kit: a layer of its own pixels ([`Layer`]) that gets one dark outline and one shadow,
//! and what is drawn on it: pleats along any curve ([`sweep`]), its arms ([`bellows`]), somebody folded ([`folded`]),
//! its two boards ([`board`]).

use bf_core::dmath;
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::font;
use bf_picture::img::Img;

use super::kit::{P2, lerp, mix};

/// Its bellows: lit, dark, the ridge, the valley.
pub(super) const LIT: V3 = [255.0, 92.0, 214.0];
pub(super) const DARK: V3 = [170.0, 38.0, 146.0];
pub(super) const RIDGE: V3 = [255.0, 178.0, 240.0];
pub(super) const VALLEY: V3 = [46.0, 16.0, 44.0];
/// Its boards: cream, their shade, keys white and black, the buttons, chrome, the strap.
pub(super) const CREAM: V3 = [250.0, 238.0, 214.0];
pub(super) const SHADE: V3 = [198.0, 172.0, 150.0];
pub(super) const WHITE: V3 = [252.0, 250.0, 244.0];
pub(super) const BLACK: V3 = [34.0, 28.0, 44.0];
pub(super) const PEARL: V3 = [120.0, 190.0, 220.0];
pub(super) const CHROME: V3 = [226.0, 238.0, 246.0];
pub(super) const STRAP: V3 = [120.0, 62.0, 40.0];
pub(super) const INK: V3 = [20.0, 10.0, 26.0];
/// Every shadow's colour.
pub(super) const DUSK: V3 = [18.0, 8.0, 34.0];

pub(super) fn dimmed(c: V3, k: f64) -> V3 {
    c.map(|v| (v * k).clamp(0.0, 255.0))
}

fn bytes(c: V3) -> [u8; 3] {
    c.map(|v| v as u8)
}

/// Pixels over the picture, drawn before they are laid on it: whether each is there, and its colour.
pub(super) struct Layer {
    px: Vec<[u8; 4]>,
    /// The part of it that has been drawn on: x from, to, y from, to.
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
}

impl Layer {
    pub(super) fn new() -> Layer {
        Layer {
            px: vec![[0; 4]; W * H],
            x0: W,
            x1: 0,
            y0: H,
            y1: 0,
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.x1 < self.x0 || self.y1 < self.y0
    }

    pub(super) fn put(&mut self, x: i64, y: i64, c: V3) {
        if x < 0 || y < 0 || x >= W as i64 || y >= H as i64 {
            return;
        }
        let (x, y) = (x as usize, y as usize);
        let [r, g, b] = bytes(c);
        self.px[y * W + x] = [r, g, b, 255];
        self.x0 = self.x0.min(x);
        self.x1 = self.x1.max(x);
        self.y0 = self.y0.min(y);
        self.y1 = self.y1.max(y);
    }

    pub(super) fn has(&self, x: usize, y: usize) -> bool {
        self.px[y * W + x][3] > 0
    }

    /// The middle of what is on it, across.
    pub(super) fn middle(&self) -> f64 {
        0.5 * (self.x0 + self.x1) as f64
    }

    /// The pixels on it, as `y * W + x`.
    pub(super) fn spots(&self) -> Vec<usize> {
        if self.is_empty() {
            return Vec::new();
        }
        (self.y0..=self.y1)
            .flat_map(|y| (self.x0..=self.x1).map(move |x| (x, y)))
            .filter(|&(x, y)| self.has(x, y))
            .map(|(x, y)| y * W + x)
            .collect()
    }

    /// One pixel of `col` round everything on it.
    pub(super) fn outline(&mut self, col: V3) {
        if self.is_empty() {
            return;
        }
        let (x0, x1) = (self.x0.saturating_sub(1), (self.x1 + 1).min(W - 1));
        let (y0, y1) = (self.y0.saturating_sub(1), (self.y1 + 1).min(H - 1));
        let mut edge = Vec::new();
        for y in y0..=y1 {
            for x in x0..=x1 {
                if self.has(x, y) {
                    continue;
                }
                let near = (x > 0 && self.has(x - 1, y))
                    || (x + 1 < W && self.has(x + 1, y))
                    || (y > 0 && self.has(x, y - 1))
                    || (y + 1 < H && self.has(x, y + 1));
                if near {
                    edge.push((x, y));
                }
            }
        }
        for (x, y) in edge {
            self.put(x as i64, y as i64, col);
        }
    }

    /// Lays it on the picture `out` (its first three channels), `a` strong.
    pub(super) fn lay(&self, out: &mut Img<u8>, a: f64) {
        if self.is_empty() {
            return;
        }
        for y in self.y0..=self.y1 {
            for x in self.x0..=self.x1 {
                let q = self.px[y * W + x];
                if q[3] == 0 {
                    continue;
                }
                let i = (y * W + x) * out.c;
                for (d, s) in out.data[i..i + 3].iter_mut().zip(q) {
                    *d = if a >= 0.999 {
                        s
                    } else {
                        lerp(f64::from(*d), f64::from(s), a) as u8
                    };
                }
            }
        }
    }

    /// Lays its shadow, `dx` to the right and `dy` down, `a` dark.
    pub(super) fn shade(&self, out: &mut Img<u8>, dx: i64, dy: i64, a: f64) {
        if self.is_empty() {
            return;
        }
        for y in self.y0..=self.y1 {
            for x in self.x0..=self.x1 {
                if !self.has(x, y) {
                    continue;
                }
                let (x, y) = (x as i64 + dx, y as i64 + dy);
                if x < 0 || y < 0 || x >= W as i64 || y >= H as i64 {
                    continue;
                }
                let i = (y as usize * W + x as usize) * out.c;
                for (d, s) in out.data[i..i + 3].iter_mut().zip(DUSK) {
                    *d = lerp(f64::from(*d), s, a) as u8;
                }
            }
        }
    }

    // ------------------------------------------------------------ simple shapes

    /// A filled polygon.
    pub(super) fn fill(&mut self, pts: &[P2], c: V3) {
        super::kit::spans(pts, |x, y| self.put(x, y, c));
    }

    pub(super) fn line(&mut self, p: P2, q: P2, w: f64, c: V3) {
        super::kit::along(p, q, w, |x, y, _, _| self.put(x, y, c));
    }

    pub(super) fn oval(&mut self, c: P2, rx: f64, ry: f64, col: V3) {
        super::kit::round(c, rx, ry, |x, y, _| self.put(x, y, col));
    }

    /// An upright box, `x0` to `x1` and `y0` to `y1`, both ends in it.
    pub(super) fn rect(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, c: V3) {
        for y in y0.round() as i64..=y1.round() as i64 {
            for x in x0.round() as i64..=x1.round() as i64 {
                self.put(x, y, c);
            }
        }
    }
}

// ------------------------------------------------------------------ curves

/// `n` points on the way from `a` to `b`.
pub(super) fn straight(a: P2, b: P2) -> Vec<P2> {
    (0..=24)
        .map(|i| super::kit::lerp_p(a, b, f64::from(i) / 24.0))
        .collect()
}

/// A curve from `a` to `d` that leaves toward `b` and arrives from `c`.
pub(super) fn bezier(a: P2, b: P2, c: P2, d: P2) -> Vec<P2> {
    (0..=48)
        .map(|i| {
            let t = f64::from(i) / 48.0;
            let u = 1.0 - t;
            let w = [u * u * u, 3.0 * t * u * u, 3.0 * t * t * u, t * t * t];
            (
                w[0] * a.0 + w[1] * b.0 + w[2] * c.0 + w[3] * d.0,
                w[0] * a.1 + w[1] * b.1 + w[2] * c.1 + w[3] * d.1,
            )
        })
        .collect()
}

pub(super) fn length(pts: &[P2]) -> f64 {
    pts.windows(2).map(|w| super::kit::dist(w[0], w[1])).sum()
}

/// Goes along `pts` and across it: `half(s)` is half its width in pixels at `s` (0 to 1 along it), and `shade(s, v)`
/// its colour there, `v` from -1 to 1 across it (`None`: nothing).
pub(super) fn sweep(
    l: &mut Layer,
    pts: &[P2],
    half: impl Fn(f64) -> f64,
    mut shade: impl FnMut(f64, f64) -> Option<V3>,
) {
    let mut cum = vec![0.0];
    for w in pts.windows(2) {
        cum.push(cum[cum.len() - 1] + super::kit::dist(w[0], w[1]));
    }
    let tot = cum[cum.len() - 1];
    if tot < 1e-6 {
        return;
    }
    let n = ((tot * 3.0) as usize).max(12);
    let mut j = 0;
    let at = |s: f64, j: &mut usize| -> P2 {
        let d = (s * tot).clamp(0.0, tot);
        while *j + 2 < cum.len() && cum[*j + 1] < d {
            *j += 1;
        }
        while *j > 0 && cum[*j] > d {
            *j -= 1;
        }
        let u = (d - cum[*j]) / (cum[*j + 1] - cum[*j]).max(1e-9);
        super::kit::lerp_p(pts[*j], pts[*j + 1], u)
    };
    // (its way is taken over a few pixels: a bend must not tear)
    let eps = (4.0 / tot).min(0.2);
    for i in 0..=n {
        let s = i as f64 / n as f64;
        let p = at(s, &mut j);
        let (a, b) = (at(s - eps, &mut j), at(s + eps, &mut j));
        let (gx, gy) = (b.0 - a.0, b.1 - a.1);
        let q = dmath::hypot(gx, gy).max(1e-9);
        let (nx, ny) = (-gy / q, gx / q);
        let h = half(s);
        let m = ((h * 5.0) as usize).max(3);
        for k in 0..=m {
            let v = -1.0 + 2.0 * k as f64 / m as f64;
            if let Some(c) = shade(s, v) {
                let (x, y) = (p.0 + nx * v * h, p.1 + ny * v * h);
                l.put((x).round() as i64, (y).round() as i64, c);
            }
        }
    }
}

/// 0 in the valley between two pleats, 1 on a ridge, of `n` pleats along `s`; and whether `s` is on a pleat's first
/// half.
fn tooth(s: f64, n: f64) -> (f64, bool) {
    let x = (s * n).rem_euclid(1.0);
    (1.0 - (2.0 * x - 1.0).abs(), x < 0.5)
}

/// Bellows along `pts`: `n` pleats, `h` pixels to either side.
pub(super) fn bellows(l: &mut Layer, pts: &[P2], n: usize, h: f64) {
    cloth(l, pts, n, h, [LIT, DARK, RIDGE, VALLEY], 0.6);
}

/// The same in any colours (lit, dark, ridge, valley); its valleys are `deep` as wide as its ridges.
pub(super) fn cloth(l: &mut Layer, pts: &[P2], n: usize, h: f64, c: [V3; 4], deep: f64) {
    let n = n as f64;
    let [lit, dark, ridge, valley] = c;
    sweep(
        l,
        pts,
        |s| h * (deep + (1.0 - deep) * tooth(s, n).0),
        |s, v| {
            let (t, first) = tooth(s, n);
            Some(if t < 0.2 {
                valley
            } else if t > 0.8 {
                if v.abs() > 0.8 { CHROME } else { ridge }
            } else {
                let c = if first { lit } else { dark };
                if v.abs() > 0.86 { dimmed(c, 0.7) } else { c }
            })
        },
    );
}

// ------------------------------------------------------------------ somebody folded

/// Whom it has folded: his colour, his instrument (square, RGBA), how full of health his rim is.
pub(super) struct Who<'a> {
    pub(super) col: V3,
    pub(super) tool: &'a Img<u8>,
    pub(super) hp: f64,
}

/// A dark colour's pleats need some light to be seen at all.
pub(super) fn readable(c: V3) -> V3 {
    let lum = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
    if lum < 86.0 {
        mix(c, [196.0, 190.0, 226.0], 0.42 * (1.0 - lum / 86.0))
    } else {
        c
    }
}

/// Him along `pts`, in `n` pleats, `h` pixels to either side: two half glass balls with his rim are the two ends, his
/// instrument lies across the pleats in the middle, whole, and bent once per pleat: that is who he is.
pub(super) fn folded(l: &mut Layer, pts: &[P2], who: &Who<'_>, n: usize, h: f64) {
    let long = length(pts);
    let col = readable(who.col);
    // how much of it the two ends are: half a ball each, but never more than that much of him
    let cap = (0.62 * h / long.max(1.0)).clamp(0.07, 0.17);
    let nf = n as f64;
    let inner = |s: f64| (s - cap) / (1.0 - 2.0 * cap);
    let round = |s: f64| -> f64 {
        let u = if s < cap {
            (cap - s) / cap
        } else if s > 1.0 - cap {
            (s - 1.0 + cap) / cap
        } else {
            return 1.0;
        };
        0.12 + 0.88 * (1.0 - u * u).max(0.0).sqrt()
    };
    // (his instrument keeps its size, and is folded together when there is less room than that)
    let side = who.tool.w as f64;
    let room = long * (1.0 - 1.2 * cap);
    let squeeze = (side * 0.86 / room.max(1.0)).max(1.0);
    let half = |s: f64| -> f64 {
        let t = if s < cap || s > 1.0 - cap {
            0.92
        } else {
            tooth(inner(s), nf).0
        };
        h * round(s) * (0.72 + 0.28 * t)
    };
    // (a line round it, so that it stands off any colour: a pale one on somebody dark)
    let line = if 0.3 * col[0] + 0.59 * col[1] + 0.11 * col[2] < 112.0 {
        [226.0, 208.0, 184.0]
    } else {
        INK
    };
    let tool = |s: f64, v: f64| -> Option<(V3, bool)> {
        let x = (s - 0.5) * long * squeeze + 0.5 * side;
        let y = v + 0.5 * side;
        let at = |x: f64, y: f64| -> Option<V3> {
            if x < 0.0 || y < 0.0 || x >= side || y >= side {
                return None;
            }
            let i = (y as usize * who.tool.w + x as usize) * 4;
            let q = &who.tool.data[i..i + 4];
            (q[3] > 127).then(|| [f64::from(q[0]), f64::from(q[1]), f64::from(q[2])])
        };
        if let Some(c) = at(x, y) {
            return Some((c, true));
        }
        let near = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
            .iter()
            .any(|d| at(x + d.0 * squeeze, y + d.1).is_some());
        near.then_some((line, false))
    };
    sweep(l, pts, half, |s, v| {
        let hh = half(s);
        let end = s < cap || s > 1.0 - cap;
        if end {
            // glass: his rim, a dark line, the light on it
            let u = if s < cap {
                (cap - s) / cap
            } else {
                (s - 1.0 + cap) / cap
            };
            let along = u * cap * long;
            let from_edge = ((1.0 - v.abs()) * hh).min(cap * long - along);
            let c = if from_edge < 3.2 {
                // (his health goes out of the rim from the far end)
                if 0.5 + 0.5 * v < 1.0 - who.hp {
                    dimmed(col, 0.42)
                } else {
                    col
                }
            } else if from_edge < 4.4 {
                INK
            } else if v < -0.35 && u < 0.5 {
                [255.0; 3]
            } else {
                mix([222.0, 230.0, 234.0], [150.0, 150.0, 168.0], 0.5 + 0.5 * v)
            };
            return Some(c);
        }
        let (t, first) = tooth(inner(s), nf);
        let k: f64 = if first { 0.55 } else { 1.12 };
        if t < 0.16 {
            return Some(mix(dimmed(col, 0.22), INK, 0.35));
        }
        if t > 0.84 && v.abs() > 0.84 {
            return Some(CHROME);
        }
        let base = mix(mix(col, [255.0; 3], 0.12), dimmed(col, 0.82), 0.5 + 0.5 * v);
        let c = dimmed(base, k);
        Some(if t > 0.84 { mix(c, [255.0; 3], 0.55) } else { c })
    });
    sweep(
        l,
        pts,
        |_| 0.5 * side + 2.0,
        |s, v| {
            if s < cap || s > 1.0 - cap {
                return None;
            }
            let (t, first) = tooth(inner(s), nf);
            tool(s, v * (0.5 * side + 2.0) + 2.0 * (t - 0.5)).map(|(c, his)| match (his, first) {
                (true, true) => dimmed(c, 0.86),
                (true, false) => dimmed(c, 1.1),
                _ => c,
            })
        },
    );
}

/// A glass ball without any air in it, `sag` flat (0 to 1): its middle would be at `c`, its radius is `r`. Its rim
/// says how much health it has, if there is one (`ring`, 0 to 1).
pub(super) fn limp(l: &mut Layer, c: P2, r: f64, sag: f64, who: &Who<'_>, ring: f64) {
    let (kx, ky) = (1.0 + 0.42 * sag, 1.0 - 0.62 * sag);
    // (it lies on the floor as it did)
    let c = (c.0, c.1 + r * (1.0 - ky) * 0.94);
    let rim = lerp(1.0, 1.17, ring) * r;
    let inner = lerp(0.94, 0.83, ring);
    let n = who.tool.w as f64;
    let (w, h) = ((rim * kx).ceil() as i64, (rim * ky).ceil() as i64);
    for y in -h..=h {
        for x in -w..=w {
            let (u, v) = (x as f64 / (rim * kx), y as f64 / (rim * ky));
            // (it hangs down over its own edge a little, more on one side)
            let v = v - 0.10 * sag * dmath::cos(3.1 * u + 0.6);
            let q = dmath::hypot(u, v);
            if q > 1.0 {
                continue;
            }
            let col = if q > inner {
                let a = dmath::atan2(u, -v).rem_euclid(dmath::TAU) / dmath::TAU;
                let c = readable(who.col);
                if a < who.hp {
                    c
                } else {
                    dimmed(c, lerp(1.0, 0.42, ring))
                }
            } else {
                let glass = mix(
                    mix([246.0, 240.0, 250.0], who.col, 0.18),
                    who.col,
                    0.30 * (0.5 + 0.5 * v),
                );
                let (tx, ty) = ((0.5 + 0.5 * u / 0.86 * 1.02) * n, (0.5 + 0.5 * v / 0.86 * 1.02) * n);
                let i = (ty.clamp(0.0, n - 1.0) as usize * who.tool.w + tx.clamp(0.0, n - 1.0) as usize) * who.tool.c;
                let t = &who.tool.data[i..i + 4];
                if t[3] > 90 {
                    [0, 1, 2].map(|j| f64::from(t[j]))
                } else if (-0.62..-0.34).contains(&u) && (-0.6..-0.3).contains(&v) {
                    [255.0; 3]
                } else {
                    // a wrinkle or two
                    let fold = ((u * 3.0 + v * 1.4) * 2.0).rem_euclid(2.0);
                    if sag > 0.4 && fold < 0.16 {
                        dimmed(glass, 0.82)
                    } else {
                        glass
                    }
                }
            };
            l.put(c.0.round() as i64 + x, c.1.round() as i64 + y, col);
        }
    }
}

// ------------------------------------------------------------------ its boards

/// Which of its two boards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Keys,
    Buttons,
}

/// The size of a board (across, along), pixels at a ball of 22.
pub(super) const KEYS: (f64, f64) = (23.0, 53.0);
pub(super) const BUTTONS: (f64, f64) = (19.0, 48.0);

/// The colour of a board at `u` across it (from the side away from the bellows for the keys, from the bellows for the
/// buttons) and `v` along it, both in its own pixels.
fn board_at(side: Side, u: f64, v: f64) -> Option<V3> {
    let (w, h) = match side {
        Side::Keys => KEYS,
        Side::Buttons => BUTTONS,
    };
    if u < 0.0 || v < 0.0 || u >= w || v >= h {
        return None;
    }
    // (its corners are round)
    let (cu, cv) = (u.min(w - 1.0 - u), v.min(h - 1.0 - v));
    if cu + cv < 1.6 {
        return None;
    }
    let corner = cv < 4.5;
    Some(match side {
        Side::Keys => {
            if u < 11.5 {
                // the keys, white and black, on its outer side
                if !(2.0..h - 3.0).contains(&v) {
                    return None;
                }
                let m = (v / 6.0).floor();
                let r = v - 6.0 * m;
                if r < 3.6 && u > 4.5 && m > 0.5 && !matches!(m as i64 % 7, 3 | 0) {
                    BLACK
                } else if (1.0..2.0).contains(&r) {
                    [150.0, 146.0, 160.0]
                } else {
                    WHITE
                }
            } else if corner && u > w - 6.0 {
                CHROME
            } else if v > h - 5.0 || u > w - 2.5 {
                SHADE
            } else if (13.5..18.0).contains(&u) && (7.0..h - 9.0).contains(&v) && (v as i64 % 5) < 2 {
                [190.0, 60.0, 160.0]
            } else {
                CREAM
            }
        }
        Side::Buttons => {
            if u > w - 4.0 && (3.0..h - 6.0).contains(&v) {
                STRAP
            } else if corner && u < 5.0 {
                CHROME
            } else if v > h - 5.0 || u < 2.5 {
                SHADE
            } else {
                let col = ((u - 4.5) / 3.7).floor();
                if (0.0..3.0).contains(&col) && (5.0..h - 7.0).contains(&v) {
                    let (du, dv) = (u - 4.5 - 3.7 * col, (v - 5.0 + 1.6 * col).rem_euclid(5.0));
                    if du < 2.6 && dv < 2.6 {
                        return Some(if du < 1.0 && dv < 1.0 { [255.0; 3] } else { PEARL });
                    }
                }
                CREAM
            }
        }
    })
}

/// Draws a board, its middle at `c`, the way across it (see the engine's `Hand`) at the angle `a` on the picture, `k`
/// times its size.
pub(super) fn board(l: &mut Layer, side: Side, c: P2, a: f64, k: f64) {
    let (w, h) = match side {
        Side::Keys => KEYS,
        Side::Buttons => BUTTONS,
    };
    let (co, si) = (dmath::cos(a), dmath::sin(a));
    let r = 0.5 * dmath::hypot(w, h) * k + 2.0;
    for y in (c.1 - r) as i64..=(c.1 + r) as i64 {
        for x in (c.0 - r) as i64..=(c.0 + r) as i64 {
            let (dx, dy) = ((x as f64 - c.0) / k, (y as f64 - c.1) / k);
            let (u, v) = (dx * co + dy * si + 0.5 * w, -dx * si + dy * co + 0.5 * h);
            if let Some(col) = board_at(side, u, v) {
                l.put(x, y, col);
            }
        }
    }
}

// ------------------------------------------------------------------ a number

/// `n` on a little dark plate, its middle at `c`, as the balls have theirs: straight on the bytes of the picture.
pub(super) fn number(out: &mut Img<u8>, n: i64, c: P2) {
    let m = font::text_mask(&n.max(0).to_string(), 1);
    let (w, h) = (m.w as i64, m.h as i64);
    let (x0, y0) = ((c.0 - 0.5 * w as f64).round() as i64, c.1.round() as i64 - h / 2);
    for y in y0 - 2..y0 + h + 2 {
        for x in x0 - 2..x0 + w + 2 {
            if x < 0 || y < 0 || x >= W as i64 || y >= H as i64 {
                continue;
            }
            let i = (y as usize * W + x as usize) * out.c;
            for (d, s) in out.data[i..i + 3].iter_mut().zip([14.0, 10.0, 20.0]) {
                *d = lerp(f64::from(*d), s, 0.82) as u8;
            }
        }
    }
    font::stamp(out, &m, x0 as i32, y0 as i32, [255, 244, 224], None, false, 1.0);
}
