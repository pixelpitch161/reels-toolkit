//! The carpets as they lie on the floor: what is woven into them, and which pixels of the canvas one covers.

use bf_picture::camera::V3;
use bf_picture::look::CanvasCtx;

use super::kit::{W2, lerp, mix, ss};
use super::solid::{DIAMOND, EDGE};
use super::tints::{BRASS, DRED, GOLD, INK, LRED, RED, WHITE};

/// A carpet's colour under the light that falls on the floor there: never quite dark, so that it is red in every arena.
pub(super) fn lit(alb: V3, ic: V3) -> V3 {
    let k = ((ic[0] + ic[1] + ic[2]) / 3.0).clamp(0.52, 1.12);
    std::array::from_fn(|c| {
        // (a little of the light's own colour)
        let own = if k > 1e-6 { (ic[c] / k).clamp(0.8, 1.2) } else { 1.0 };
        alb[c] * k * (0.6 + 0.4 * own)
    })
}

/// What is woven `s` along a runner and `v` across it (-1 to 1).
pub(super) fn runner(s: f64, v: f64) -> V3 {
    let a = v.abs();
    if (EDGE.0..EDGE.1).contains(&a) {
        // (a gold band with a bright line in it)
        return if (a - 0.81).abs() < 0.03 {
            GOLD
        } else {
            mix(GOLD, BRASS, 0.45)
        };
    }
    let m = (s.rem_euclid(DIAMOND) / DIAMOND - 0.5).abs() * DIAMOND / 0.13;
    let d = m + a / 0.26;
    if d < 0.42 {
        GOLD
    } else if d < 1.0 {
        DRED
    } else if a > 0.95 {
        mix(RED, DRED, 0.6)
    } else {
        RED
    }
}

/// A way on the floor with a carpet on it.
#[derive(Clone, Debug, Default)]
pub(super) struct Strip {
    /// Its middle line, and how far along each point is.
    pts: Vec<(W2, f64)>,
    pub(super) half: f64,
    /// How much further its pattern begins.
    pub(super) ph: f64,
    /// Whether its beginning and its end have tassels.
    pub(super) fringe: (bool, bool),
}

impl Strip {
    pub(super) fn new(line: impl IntoIterator<Item = W2>, half: f64) -> Strip {
        let mut pts: Vec<(W2, f64)> = Vec::new();
        for q in line {
            let s = match pts.last() {
                Some(&(p, s)) => {
                    let d = far(p, q);
                    if d < 0.02 {
                        continue;
                    }
                    s + d
                }
                None => 0.0,
            };
            pts.push((q, s));
        }
        Strip {
            pts,
            half,
            ph: 0.0,
            fringe: (true, true),
        }
    }

    pub(super) fn len(&self) -> f64 {
        self.pts.last().map_or(0.0, |p| p.1)
    }

    /// The place `s` along it, and which way it goes there.
    pub(super) fn at(&self, s: f64) -> (W2, W2) {
        let n = self.pts.len();
        if n < 2 {
            return (self.pts.first().map_or([0.0; 2], |p| p.0), [1.0, 0.0]);
        }
        let i = self.pts.partition_point(|p| p.1 <= s).clamp(1, n - 1);
        let ((a, s0), (b, s1)) = (self.pts[i - 1], self.pts[i]);
        let l = (s1 - s0).max(1e-9);
        let u = (s - s0) / l;
        (
            [lerp(a[0], b[0], u), lerp(a[1], b[1], u)],
            [(b[0] - a[0]) / l, (b[1] - a[1]) / l],
        )
    }

    /// Only from `s0` to `s1` of it.
    pub(super) fn cut(&self, s0: f64, s1: f64) -> Strip {
        let s0 = s0.max(0.0);
        let s1 = s1.min(self.len());
        if s1 - s0 < 0.03 {
            return Strip {
                pts: Vec::new(),
                ..self.clone()
            };
        }
        let mut line = vec![self.at(s0).0];
        line.extend(self.pts.iter().filter(|p| p.1 > s0 && p.1 < s1).map(|p| p.0));
        line.push(self.at(s1).0);
        Strip {
            ph: self.ph + s0,
            fringe: self.fringe,
            ..Strip::new(line, self.half)
        }
    }

    /// How far along and how far across it (-1 to 1 is on it) `q` is, if it is on it or right beside it.
    fn find(&self, q: W2) -> Option<(f64, f64)> {
        let more = self.half + 0.2;
        let mut best: Option<(f64, f64, f64)> = None;
        for (i, w) in self.pts.windows(2).enumerate() {
            let ((a, s0), (b, s1)) = (w[0], w[1]);
            let l = s1 - s0;
            let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
            let rel = [q[0] - a[0], q[1] - a[1]];
            let along = rel[0] * u[0] + rel[1] * u[1];
            let across = rel[1] * u[0] - rel[0] * u[1];
            if across.abs() > more {
                continue;
            }
            let lo = if i == 0 { -0.2 } else { -0.02 };
            let hi = if i + 2 == self.pts.len() { l + 0.2 } else { l + 0.02 };
            if along < lo || along > hi {
                continue;
            }
            // (where two pieces meet, the nearer one)
            let off = (along - along.clamp(0.0, l)).abs() + 0.01 * across.abs();
            if best.is_none_or(|b| off < b.0) {
                best = Some((off, s0 + along, across / self.half));
            }
        }
        best.map(|b| (b.1, b.2))
    }

    /// Its colour at `q` (what lies there is `under`), if it is there: the carpet, its tassels, the line of ink round it.
    pub(super) fn colour(&self, q: W2, ic: V3) -> Option<V3> {
        const LINE: f64 = 0.032;
        const TASSEL: f64 = 0.13;
        if self.pts.len() < 2 {
            return None;
        }
        let (s, v) = self.find(q)?;
        let l = self.len();
        let side = v.abs() * self.half - self.half;
        let end = (-s).max(s - l);
        let tassels = if s < 0.0 { self.fringe.0 } else { self.fringe.1 };
        if side <= 0.0 && end <= 0.0 {
            return Some(lit(runner(s + self.ph, v), ic));
        }
        if side <= 0.0 && tassels && end <= TASSEL {
            let stripe = ((v + 1.0) * 6.5).rem_euclid(1.0) < 0.6;
            return Some(if stripe { lit(WHITE, ic) } else { lit(INK, ic) });
        }
        if side <= LINE && end <= if tassels { TASSEL + LINE } else { LINE } {
            return Some(INK.map(|c| 0.8 * c));
        }
        None
    }

    /// Lays it on the canvas.
    pub(super) fn paint(&self, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        if self.pts.len() < 2 {
            return;
        }
        let more = self.half + 0.2;
        let side = |i: usize| {
            let v = self.pts.iter().map(|p| p.0[i]);
            (
                v.clone().fold(f64::MAX, f64::min) - more,
                v.fold(f64::MIN, f64::max) + more,
            )
        };
        let (bx, by) = (side(0), side(1));
        for (j, out) in col.iter_mut().enumerate() {
            let q = [c.sxp[j], c.szp[j]];
            if q[0] < bx.0 || q[0] > bx.1 || q[1] < by.0 || q[1] > by.1 {
                continue;
            }
            if let Some(v) = self.colour(q, ic[j]) {
                *out = v;
            }
        }
    }
}

fn far(a: W2, b: W2) -> f64 {
    super::kit::dist((a[0], a[1]), (b[0], b[1]))
}

/// What is woven into the carpet that covers the whole ring, at `q` (ring frame).
pub(super) fn whole(q: W2) -> V3 {
    const DEEP: V3 = [150.0, 16.0, 40.0];
    const WOVEN: V3 = [184.0, 126.0, 44.0];
    let m = q[0].abs().max(q[1].abs());
    if m > 3.34 {
        // (round the edge, outside the ropes, it hangs in tassels)
        let along = if q[0].abs() > q[1].abs() { q[1] } else { q[0] };
        return if m > 3.42 && (along * 7.0).rem_euclid(1.0) < 0.4 {
            INK
        } else {
            WOVEN
        };
    }
    if (2.70..2.86).contains(&m) || (2.56..2.60).contains(&m) {
        return WOVEN;
    }
    if m > 2.86 {
        return mix(DEEP, DRED, 0.5);
    }
    let r = super::kit::dist((0.0, 0.0), (q[0], q[1]));
    // the crown in its middle, as the camera sees it: x to the right, y down
    let (x, y) = (
        (q[0] - q[1]) * std::f64::consts::FRAC_1_SQRT_2,
        (q[0] + q[1]) * std::f64::consts::FRAC_1_SQRT_2,
    );
    if (1.42..1.50).contains(&r) || (1.56..1.59).contains(&r) {
        return WOVEN;
    }
    if r < 1.42 {
        let foot = (0.42..0.62).contains(&y) && x.abs() < 0.8;
        let points = [(-0.62, 0.5), (0.0, 0.85), (0.62, 0.5)].iter().any(|&(c, tall)| {
            let up = 0.34 - y;
            up > 0.0 && up < tall && (x - c).abs() < 0.32 * (1.0 - up / tall)
        });
        let body = (0.0..0.34).contains(&y) && x.abs() < 0.8;
        if foot || points || body {
            return WOVEN;
        }
        return mix(DEEP, DRED, 0.35);
    }
    // diamonds all over
    let (u, v) = ((q[0] / 0.62).rem_euclid(1.0) - 0.5, (q[1] / 0.62).rem_euclid(1.0) - 0.5);
    if u.abs() + v.abs() < 0.17 {
        mix(DEEP, DRED, 0.75)
    } else if u.abs() < 0.03 || v.abs() < 0.03 {
        mix(DEEP, LRED, 0.12)
    } else {
        DEEP
    }
}

/// A red tongue on the floor from `at` along `u`, `l` long: this is where the carpet will go. `k`: how much of it there is.
#[allow(clippy::too_many_arguments)]
pub(super) fn tongue(at: W2, u: W2, half: f64, l: f64, k: f64, t: f64, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
    if k < 0.02 || l < 0.05 {
        return;
    }
    for (j, out) in col.iter_mut().enumerate() {
        let rel = [c.sxp[j] - at[0], c.szp[j] - at[1]];
        let along = rel[0] * u[0] + rel[1] * u[1];
        if along < 0.0 || along > l + 0.4 {
            continue;
        }
        let across = (rel[1] * u[0] - rel[0] * u[1]).abs();
        // chevrons that run ahead of it
        let edge = half * (1.0 - ss(l - 0.4, l + 0.35, along));
        if across > edge {
            continue;
        }
        let wave = ((along + 0.8 * across - 2.6 * t) / 0.52).rem_euclid(1.0);
        let on = wave < 0.42 || across > edge - 0.05;
        if on {
            *out = mix(*out, lit(RED, ic[j]), 0.82 * k);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_strip_is_where_its_line_is() {
        let s = Strip::new([[0.0, 0.0], [1.0, 0.0], [2.0, 0.5]], 0.62);
        assert!(s.colour([0.5, 0.0], [1.0; 3]).is_some());
        assert!(s.colour([1.8, 0.4], [1.0; 3]).is_some());
        assert!(s.colour([0.5, 0.9], [1.0; 3]).is_none());
        assert!(s.colour([-0.5, 0.0], [1.0; 3]).is_none());
        assert!((s.cut(0.5, 1.0).len() - 0.5).abs() < 1e-9);
        assert_eq!(s.cut(1.0, 0.5).len(), 0.0);
        let (q, u) = s.at(0.25);
        assert!((q[0] - 0.25).abs() < 1e-9 && (u[0] - 1.0).abs() < 1e-9);
    }

    #[test]
    fn a_carpet_is_red_in_the_dark_too() {
        let c = lit(RED, [0.05; 3]);
        assert!(c[0] > 80.0 && c[0] > 3.0 * c[1], "{c:?}");
    }
}
