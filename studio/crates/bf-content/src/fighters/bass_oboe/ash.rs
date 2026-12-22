//! The enemy's end: it dies of old age. In the held blow its last years run by beside it (AGE 97, 98, 99, 100) while it
//! goes grey from the foot up; it stands a moment; then it falls to ash from the top down, straight, and its beard lies on the
//! heap. Before the video starts over, the ash goes the same way back.
//!
//! Points on the canvas are `[x, z, y]`: across the screen, down it toward the camera, and up.

use bf_core::dmath;
use bf_picture::camera::{Cam, V3};
use bf_picture::raster::Frame;

use super::cel::{Cel, INK, Rays, set, times, under};
use super::kit::{P2, ring, ss};
use super::part::{Mound, Tug};
use super::vfx::{noise3, rnd};

/// Quarter beats after the K.O.: the years, one each quarter, the grey over the whole ball, the last tick, the fall
/// from and to.
const YEARS: [&str; 4] = ["AGE 97", "AGE 98", "AGE 99", "AGE 100"];
const GREY: f64 = 3.2;
const TICK: f64 = 8.0;
const FALLS: [f64; 2] = [8.2, 12.8];
/// The heap's reach and height, in units.
const WIDE: f64 = 0.95;
const HIGH: f64 = 0.46;
/// The ash, lit to dark.
const ASH: [V3; 4] = [
    [222.0, 216.0, 210.0],
    [176.0, 170.0, 174.0],
    [128.0, 122.0, 136.0],
    [86.0, 80.0, 100.0],
];
const SPARKLE: V3 = [255.0, 250.0, 236.0];
/// How near the heap's middle the winner's ball may stand: beside it, behind it; and no further out than this.
const CLEAR: [f64; 2] = [1.6, 1.4];
const OUT: f64 = 2.3;

/// The enemy's end.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Ash {
    /// The K.O., and a quarter beat.
    pub t0: f64,
    q: f64,
    /// Where it stands, and its colour.
    pub at: [f64; 2],
    col: V3,
    /// The ash goes back up from here on, and is a ball again here.
    back: [f64; 2],
}

/// The ball's middle and radius on the screen, and what was there before it was drawn.
pub(super) struct Before {
    s: P2,
    r: f64,
    cel: Cel,
}

impl Ash {
    pub fn new(t0: f64, beat: f64, at: [f64; 2], col: V3, back: [f64; 2]) -> Ash {
        Ash {
            t0,
            q: beat / 4.0,
            at,
            col,
            back,
        }
    }

    /// Quarter beats after the K.O., running back once the video goes home.
    fn now(&self, t: f64) -> f64 {
        let q = (t - self.t0) / self.q;
        if t < self.back[0] {
            return q;
        }
        let u = ((t - self.back[0]) / (self.back[1] - self.back[0])).clamp(0.0, 1.0);
        FALLS[1] * (1.0 - u)
    }

    /// How far it has fallen at `t`, 0 to 1.
    pub fn fallen(&self, t: f64) -> f64 {
        ((self.now(t) - FALLS[0]) / (FALLS[1] - FALLS[0])).clamp(0.0, 1.0)
    }

    /// How big the heap is at `t`, 0 to 1.
    fn heaped(&self, t: f64) -> f64 {
        ss(0.0, 1.0, 1.15 * self.fallen(t))
    }

    /// How far its chin is lifted off its place, `[z, y]`: the heap grows under it and takes it up to its top.
    pub fn chin(&self, t: f64) -> [f64; 2] {
        let k = self.heaped(t);
        [-0.28 * k, (HIGH - 0.13) * k]
    }

    /// The heap under the beard.
    pub fn tug(&self, t: f64) -> Tug {
        let k = self.heaped(t);
        Tug {
            mound: (k > 0.0).then(|| Mound {
                at: ring(self.at[0], self.at[1] + 0.12),
                high: (HIGH + 0.03) * k,
                top: 0.12,
                foot: 1.02,
            }),
            ..Tug::default()
        }
    }

    /// The year that is written beside it at `t`, how big a dot of it is, and how much of it has crumbled away. The last
    /// year jumps, and so does the last tick.
    pub fn year(&self, t: f64) -> Option<(&'static str, i64, f64)> {
        let q = self.now(t);
        if !(0.0..FALLS[1]).contains(&q) || t >= self.back[0] {
            return None;
        }
        let i = (q as usize).min(3);
        let jumps = i == 3 && (q < 3.7 || (TICK..TICK + 0.7).contains(&q));
        Some((YEARS[i], if jumps { 3 } else { 2 }, self.fallen(t)))
    }

    /// Where the winner, whose last place is `from`, comes to stand, `[x, z]`: the ring's middle, or the nearest place
    /// beside the heap or behind it if the heap lies there.
    pub fn leaves(&self, from: [f64; 2]) -> [f64; 2] {
        let h = [self.at[0], self.at[1] + 0.12];
        if h[0].abs() >= CLEAR[0] || h[1] <= -CLEAR[0] || h[1] >= CLEAR[1] {
            return [0.0; 2];
        }
        let far = |a: [f64; 2], b: [f64; 2]| dmath::hypot(a[0] - b[0], a[1] - b[1]);
        let cost = |p: [f64; 2]| far(p, [0.0; 2]) + far(p, from);
        [[-CLEAR[0], 0.0], [CLEAR[0], 0.0], [0.0, -CLEAR[1]]]
            .map(|d| [h[0] + d[0], h[1] + d[1]])
            .into_iter()
            .filter(|&p| ring(p[0], p[1]).iter().all(|v| v.abs() <= OUT))
            .min_by(|&a, &b| cost(a).total_cmp(&cost(b)))
            .unwrap_or([0.0; 2])
    }

    /// Keeps what is on the frame where the ball (at `s`, `r` pixels big) will be drawn.
    pub fn before(&self, fr: &Frame, s: P2, r: f64) -> Before {
        let mut cel = Cel::round([(s.0 - r, s.1 - r), (s.0 + r, s.1 + r)], 5.0);
        for (x, y) in cel.cells() {
            cel.put(x, y, under(fr, x, y));
        }
        Before { s, r, cel }
    }

    /// Draws the end over the ball that has just been drawn, `z` deep.
    pub fn draw(&self, cam: &Cam, t: f64, light: V3, before: &Before, fr: &mut Frame, z: f64) {
        let (s, r) = (before.s, before.r);
        let q = self.now(t);
        let fallen = self.fallen(t);
        let on = |x: i64, y: i64| {
            let d = [x as f64 + 0.5 - s.0, y as f64 + 0.5 - s.1];
            d[0] * d[0] + d[1] * d[1] < (r + 2.0) * (r + 2.0)
        };
        let ragged = |x: i64, y: i64| noise3(x as f64 * 0.30, y as f64 * 0.16, 3.0) - 0.5;
        // it goes grey from the foot up
        let level = s.1 + r + 5.0 - (2.0 * r + 14.0) * (q / GREY).clamp(0.0, 1.0);
        for (x, y) in before.cel.cells().filter(|&(x, y)| on(x, y)) {
            let up = level + 7.0 * (noise3(x as f64 * 0.2, y as f64 * 0.2, 1.0) - 0.5);
            if y as f64 > up {
                let c = under(fr, x, y);
                let g = 0.3 * c[0] + 0.55 * c[1] + 0.15 * c[2];
                // a pale line runs ahead of it
                let g = if (y as f64) < up + 1.5 && q < GREY {
                    238.0
                } else {
                    0.88 * g + 10.0
                };
                set(fr, x, y, [g, 0.98 * g, 1.03 * g], z);
            }
        }
        if fallen <= 0.0 {
            return;
        }
        // from the top down it is not there any more
        let cut = s.1 - r - 8.0 + (2.0 * r + 14.0) * dmath::pow(fallen, 0.85);
        let rag = 13.0 * (4.0 * fallen).min(1.0);
        for (x, y) in before.cel.cells() {
            if (fallen >= 1.0 || (y as f64) < cut + rag * ragged(x, y))
                && let Some(c) = before.cel.get(x, y)
            {
                set(fr, x, y, c, z);
            }
        }
        self.heap(cam, t, light, fr, z);
        if fallen < 1.0 {
            self.grains(t, s, r, cut, light, fr, z);
        }
    }

    /// The heap, layer by layer from its top.
    fn heap(&self, cam: &Cam, t: f64, light: V3, fr: &mut Frame, z: f64) {
        let k = self.heaped(t);
        let c = [self.at[0], self.at[1] + 0.12];
        let corner = |x: f64, d: f64, h: f64| super::kit::px(cam, c[0] + x, c[1] + d, h).0;
        let far = 1.08 * WIDE;
        let mut cel = Cel::round(
            [
                corner(-far, 0.0, 0.0),
                corner(far, 0.0, 0.0),
                corner(0.0, far, 0.0),
                corner(0.0, -far, HIGH),
            ],
            2.0,
        );
        let rays = Rays::new(cam, &cel);
        let high = HIGH * k;
        // it is steep at the top and runs out flat, with small slides in it
        let slope = |far: f64| (1.0 - far / (WIDE * k)).max(0.0);
        for (x, y) in cel.cells() {
            let base = rays.hit(x, y, 0.0);
            let lump = 0.09 * (noise3(base[0] * 5.0, base[1] * 5.0, 2.0) - 0.5);
            let mut h = high;
            while h > -0.001 {
                let p = rays.hit(x, y, h.max(0.0));
                let d = [p[0] - c[0], (p[1] - c[1]) * 1.05];
                let r = (d[0] * d[0] + d[1] * d[1]).sqrt();
                let up = slope(r + lump);
                if h <= high * up * (0.45 + 0.55 * up) + 0.004 && up > 0.0 {
                    let g = rnd(81, (y * 640 + x) as u64);
                    let turn = dmath::atan2(d[1], d[0]);
                    let slide = noise3(turn * 3.2 + 20.0, 2.0 * r, 5.0) - 0.5;
                    let l = 0.60 - (0.34 * d[0] + 0.26 * d[1]) / (r + 0.12) + 0.34 * slide + 0.30 * (g - 0.5);
                    let col = if g > 0.965 {
                        self.col
                    } else if g < 0.02 {
                        SPARKLE
                    } else {
                        ASH[[0.74, 0.46, 0.22].iter().position(|&v| l > v).unwrap_or(3)]
                    };
                    cel.put(x, y, times(col, light));
                    break;
                }
                h -= 0.022;
            }
        }
        cel.ink(INK);
        cel.lay(fr, z);
    }

    /// What falls: straight down its face.
    #[allow(clippy::too_many_arguments)]
    fn grains(&self, t: f64, s: P2, r: f64, cut: f64, light: V3, fr: &mut Frame, z: f64) {
        let moment = (t * 20.0) as u64;
        for i in 0..230 {
            let g = |j: u64| rnd(8200 + moment, i * 4 + j);
            let x = s.0 + 1.1 * r * (g(0) + g(1) - 1.0);
            let y = cut + dmath::pow(g(2), 0.7) * (s.1 + 0.9 * r - cut + 4.0);
            let col = if i % 9 == 0 { self.col } else { ASH[(i % 3) as usize] };
            let long = if i % 5 == 0 { 3 } else { 2 };
            for j in 0..long {
                set(fr, x.floor() as i64, y.floor() as i64 + j, times(col, light), z);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_grey_then_falls_then_rises_again() {
        let ash = Ash::new(20.0, 0.4, [0.5, 1.0], [0.0; 3], [50.0, 51.0]);
        assert!(ash.fallen(20.0 + 0.1 * GREY) == 0.0);
        assert!(ash.fallen(21.0) > 0.0 && ash.fallen(21.0) < 1.0);
        assert_eq!((ash.fallen(21.4), ash.fallen(49.9)), (1.0, 1.0));
        assert_eq!(ash.fallen(51.0), 0.0);
        assert_eq!(ash.year(20.25).unwrap().0, "AGE 99");
        // the heap and the beard's place on it come and go with it
        assert!(ash.tug(20.5).mound.is_none() && ash.tug(30.0).mound.is_some());
        assert_eq!((ash.chin(20.5), ash.chin(51.0)), ([0.0; 2], [0.0; 2]));
    }

    #[test]
    fn the_winner_is_not_behind_the_heap() {
        let ash = |at| Ash::new(20.0, 0.4, at, [0.0; 3], [50.0, 51.0]);
        assert_eq!(ash([2.0, 0.0]).leaves([0.0, -1.0]), [0.0; 2]);
        // a heap in the middle: he stays on his own side of it
        assert!(ash([0.0, 0.0]).leaves([2.0, 0.3])[0] > 1.5);
        assert!(ash([0.0, 0.0]).leaves([-2.0, 0.3])[0] < -1.5);
        for i in 0..40 {
            let at = [f64::from(i % 8) * 0.5 - 1.8, f64::from(i / 8) * 0.6 - 1.4];
            let p = ash(at).leaves([1.0, -1.0]);
            let d = [p[0] - at[0], p[1] - at[1] - 0.12];
            assert!(d[0].abs() > 1.59 || d[1] < -1.39 || d[1] > 1.39, "{at:?} {p:?}");
            assert!(ring(p[0], p[1]).iter().all(|v| v.abs() <= OUT));
        }
    }
}
