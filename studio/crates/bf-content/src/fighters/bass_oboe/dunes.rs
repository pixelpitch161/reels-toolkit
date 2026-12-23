//! What THE LAST GRAIN leaves when the hourglass breaks: its glass in the air and on the canvas ([`shards`]), its sand
//! in the air ([`spray`]) and over the ring ([`Dunes`]): a front that rolls out to the ropes, rippled dunes that thin
//! to stripes with the canvas between them, and the tracks the balls cut through them.
//!
//! Points are `[x, z]`: across the screen and down it toward the camera. All of it is a function of the seconds since
//! the glass broke.

use std::f64::consts::SQRT_2;
use std::sync::LazyLock;

use bf_core::dmath::{self, PI};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::BAYER;
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;

use super::cel::{Cel, Plane, paint, quad, times, tri};
use super::dust::Patches;
use super::hourglass::{HIGH, LONG, SAND, walls};
use super::kit::{P2, px, ring, ss};
use super::vfx::{noise3, rnd};

// ------------------------------------------------------------------ the glass

/// How many pieces, their fall, and how high one lies.
const PIECES: u64 = 120;
const WEIGHT: f64 = 16.0;
const LIES: f64 = 0.03;
/// The canvas ends this far out on the ring's own axes, and the arena's floor is this far under it.
const APRON: f64 = 3.55;
const FLOOR: f64 = -1.1;
/// Seconds a piece lies on the canvas, at least and at most, and in which it goes.
const STAYS: [f64; 2] = [2.5, 8.0];
const GOES: f64 = 0.3;
const GLASS: [V3; 3] = [[96.0, 124.0, 206.0], [176.0, 200.0, 250.0], [250.0, 253.0, 255.0]];
const INK: V3 = [28.0, 32.0, 74.0];

/// Where piece `i` is `t` seconds after the burst: its place, its turn, whether it lies.
fn piece(i: u64, t: f64) -> Option<([f64; 2], f64, f64, bool)> {
    let r = |j: u64| rnd(211, i * 16 + j);
    // from the walls, all along the glass
    let a = (2.0 * r(0) - 1.0) * (LONG - 0.05);
    let sb = if r(1) < 0.5 { -1.0 } else { 1.0 };
    let from = [sb * walls(a, 0.0)[0], a];
    let v = [sb * (1.4 + 3.8 * r(2)), 0.8 * a + 1.6 * (r(3) + r(4) - 1.0) * 1.6];
    let up = 2.5 + 4.0 * r(5);
    let place = |t: f64| [from[0] + v[0] * t, from[1] + v[1] * t];
    let high = |t: f64| HIGH + up * t - 0.5 * WEIGHT * t * t;
    let lands = (up + (up * up + 2.0 * WEIGHT * (HIGH - LIES)).sqrt()) / WEIGHT;
    let spin = |t: f64| 2.0 * PI * r(6) + 18.0 * (r(7) - 0.5) * t;
    if t < lands {
        return Some((place(t), high(t), spin(t), false));
    }
    let at = place(lands);
    let q = ring(at[0], at[1]);
    if q[0].abs().max(q[1].abs()) < APRON {
        return Some((at, LIES, spin(lands), true));
    }
    // past the apron it falls on
    (high(t) > FLOOR).then(|| (place(t), high(t), spin(t), false))
}

/// Draws the pieces of the glass, `t` seconds after the burst: the ones in the air, or the ones that lie.
/// Fresh from the burst they are all white.
pub(super) fn shards(cam: &Cam, t: f64, lying: bool, dim: f64, arr: &mut Img<f32>) {
    let dim = if t < 0.04 { 1.0 } else { (dim + 0.2).min(1.0) };
    for i in 0..PIECES {
        let Some((at, high, spin, lies)) = piece(i, t) else {
            continue;
        };
        if lies != lying {
            continue;
        }
        let r = |j: u64| rnd(211, i * 16 + j);
        let left = if lies {
            let until = STAYS[0] + (STAYS[1] - STAYS[0]) * r(8);
            1.0 - ss(until, until + GOES, t)
        } else {
            1.0
        };
        let size = left
            * if i % 4 == 0 {
                0.17 + 0.12 * r(9)
            } else {
                0.05 + 0.11 * r(9)
            };
        if size < 0.02 {
            continue;
        }
        let (n, thin) = (3 + (r(10) * 1.99) as usize, 0.35 + 0.45 * r(11));
        let corner = |j: usize, more: f64| {
            let a = spin + 2.0 * PI * j as f64 / n as f64;
            let k = (size + more) * if j % 2 == 1 { 1.0 } else { thin };
            let y = if lies {
                0.0
            } else {
                0.6 * size * dmath::sin(1.7 * spin + 2.0 * j as f64)
            };
            px(
                cam,
                at[0] + k * dmath::cos(a),
                at[1] + (size + more) * dmath::sin(a),
                high + y,
            )
            .0
        };
        let glint = dmath::sin(2.3 * spin);
        let col = GLASS[if glint > 0.55 || t < 0.04 {
            2
        } else if glint > -0.2 {
            1
        } else {
            0
        }];
        if size > 0.12 {
            fill(arr, &(0..n).map(|j| corner(j, 0.035)).collect::<Vec<_>>(), INK);
        }
        fill(
            arr,
            &(0..n).map(|j| corner(j, 0.0)).collect::<Vec<_>>(),
            col.map(|c| c * dim),
        );
    }
}

/// Seconds the burst's light stands.
const FLASH: f64 = 0.10;

/// Draws the burst's light, `t` seconds after it: hard splinters of white and gold that shoot out all round the enemy.
pub(super) fn flash(cam: &Cam, t: f64, arr: &mut Img<f32>) {
    if !(0.0..FLASH).contains(&t) {
        return;
    }
    let left = 1.0 - t / FLASH;
    for i in 0..18u64 {
        let r = |j: u64| rnd(215, i * 8 + j);
        let a = 2.0 * PI * (i as f64 + 0.7 * r(0)) / 18.0;
        let (c, s) = (dmath::cos(a), dmath::sin(a));
        let from = 0.80 + 14.0 * t * (0.6 + 0.4 * r(1));
        let to = from + (0.7 + 1.5 * r(2)) * left;
        let wide = (0.05 + 0.10 * r(3)) * left;
        let at = |far: f64, side: f64| px(cam, far * c - side * s, far * s + side * c - 0.4, HIGH).0;
        let kite = |k: f64| {
            [
                at(from, 0.0),
                at(from + 0.25 * (to - from), k),
                at(to, 0.0),
                at(from + 0.25 * (to - from), -k),
            ]
        };
        fill(arr, &kite(wide + 0.045), SAND[3]);
        fill(arr, &kite(wide), [255.0, 253.0, 240.0]);
    }
}

/// A flat shape of three or four corners.
fn fill(arr: &mut Img<f32>, p: &[P2], col: V3) {
    let mut put = |x: i64, y: i64, _: [f64; 0]| paint(arr, x, y, col);
    if let [a, b, c] = *p {
        tri([a, b, c], [[]; 3], &mut put);
    } else if let [a, b, c, d] = *p {
        quad([a, b, c, d], [[]; 4], &mut put);
    }
}

// ------------------------------------------------------------------ the sand in the air

/// Draws the sand that is in the air `t` seconds after the burst.
pub(super) fn spray(cam: &Cam, t: f64, dim: f64, arr: &mut Img<f32>) {
    for i in 0..620u64 {
        let r = |j: u64| rnd(212, i * 8 + j);
        let y = 0.5 + (1.0 + 6.0 * r(0)) * t - 0.5 * WEIGHT * t * t;
        if y < 0.02 {
            continue;
        }
        let (a, v) = (2.0 * PI * r(1), 1.0 + 6.5 * r(2));
        // from the sand's own place: the upper bulb and the neck
        let from = [1.1 * (r(3) + r(4) - 1.0), -1.1 + 1.5 * (r(5) + r(6) - 1.0)];
        let at = [from[0] + v * dmath::cos(a) * t, from[1] + (v * dmath::sin(a) + 1.6) * t];
        let c = px(cam, at[0], at[1], y).0;
        let (x, z) = (c.0.floor() as i64, c.1.floor() as i64);
        let col = SAND[2 + (i % 4) as usize].map(|c| c * dim);
        paint(arr, x, z, col);
        if i % 5 == 0 {
            for d in [(1, 0), (0, 1), (1, 1)] {
                paint(arr, x + d.0, z + d.1, col);
            }
        } else if i % 5 < 3 {
            paint(arr, x, z - 1, col);
        }
    }
}

// ------------------------------------------------------------------ the dunes

/// The sand on the canvas, dark to bright.
const DUNE: [V3; 5] = [
    [112.0, 72.0, 44.0],
    [160.0, 108.0, 56.0],
    [204.0, 152.0, 80.0],
    [230.0, 190.0, 114.0],
    [250.0, 228.0, 166.0],
];
/// The canvas inside the ropes ends here on the ring's own axes.
const ROPES: f64 = 3.04;
/// How far the balls push it aside.
const TRACK: f64 = 0.40;
const RIDGE: f64 = 0.53;
/// A map of the canvas: how far it goes each way, and its cells a unit.
const HALF: f64 = 4.4;
const FINE: f64 = 36.0;
const SIDE: usize = 317;

/// The cell of the map at a point.
fn cell(at: [f64; 2]) -> Option<usize> {
    let [i, j] = at.map(|v| ((v + HALF) * FINE).floor());
    let n = SIDE as f64;
    (i >= 0.0 && j >= 0.0 && i < n && j < n).then(|| j as usize * SIDE + i as usize)
}

/// What never changes about the dunes at a point: how much further or less far the front is there, the ripples, the
/// patches, the fine grain, and the lone grains.
static GROUND: LazyLock<Vec<[f32; 5]>> = LazyLock::new(|| {
    (0..SIDE * SIDE)
        .map(|n| {
            let at = [n % SIDE, n / SIDE].map(|v| (v as f64 + 0.5) / FINE - HALF);
            let [x, z] = at;
            let r = (x * x + z * z).sqrt().max(1e-6);
            let ripple = (z * 0.94 + x * 0.34 + 0.55 * noise3(x * 1.1 + 5.0, z * 1.1 + 5.0, 2.0)) * 11.0;
            [
                noise3(x / r * 2.4 + 8.0, z / r * 2.4 + 8.0, 3.0) - 0.5,
                dmath::sin(ripple),
                noise3(x * 3.0 + 12.0, z * 3.0 + 19.0, 1.0) - 0.5,
                noise3(x * 9.0 + 40.0, z * 9.0 + 40.0, 2.0) * 0.4 + 0.6 * rnd(213, n as u64),
                rnd(214, n as u64),
            ]
            .map(|v| v as f32)
        })
        .collect()
});

/// `v` at `x` between the points of a line.
fn along(x: f64, line: &[[f64; 2]]) -> f64 {
    super::beard::table(line, x)
}

/// The sand of one broken hourglass.
#[derive(Clone, Debug, Default)]
pub(super) struct Dunes {
    /// When a ball first rolls over each cell of the map, in seconds since the burst, and when one first pushes a
    /// ridge up there.
    tracks: Vec<[f32; 2]>,
}

impl Dunes {
    /// Lays them for the way the balls go after the burst: each place `[x, z, height over the canvas]`, `fps` a second.
    pub fn laid(balls: &[[V3; 2]], fps: f64) -> Dunes {
        LazyLock::force(&GROUND);
        let mut tracks = vec![[f32::INFINITY; 2]; SIDE * SIDE];
        let n = (RIDGE * FINE).ceil() as i64;
        let mut last = [[f64::INFINITY; 2]; 2];
        for (i, both) in balls.iter().enumerate() {
            let t = (i as f64 / fps) as f32;
            for (q, last) in both.iter().zip(&mut last) {
                let gone = [q[0] - last[0], q[1] - last[1]];
                if q[2] > 0.08 || gone[0] * gone[0] + gone[1] * gone[1] < 1.0 / FINE / FINE {
                    continue;
                }
                *last = [q[0], q[1]];
                // it touches the canvas a little nearer to the camera than its middle seems
                let c = [q[0], q[1] + 0.04];
                for (dy, dx) in (-n..=n).flat_map(|dy| (-n..=n).map(move |dx| (dy, dx))) {
                    let d = [dx as f64 / FINE, dy as f64 / FINE];
                    let far = (d[0] * d[0] + d[1] * d[1]).sqrt();
                    if far < RIDGE
                        && let Some(i) = cell([c[0] + d[0], c[1] + d[1]])
                    {
                        let k = usize::from(far >= TRACK);
                        tracks[i][k] = tracks[i][k].min(t);
                    }
                }
            }
        }
        Dunes { tracks }
    }

    /// Draws them `t` seconds after the burst, as they lie `u` quarter beats after it, `left` of them left.
    pub fn draw(&self, f: &FrameCtx<'_>, (t, u): (f64, f64), left: f64, arr: &mut Img<f32>) {
        if left <= 0.0 || self.tracks.is_empty() {
            return;
        }
        let front = 1.05 + 3.9 * (1.0 - dmath::exp(-u / 2.0));
        // thick at first; then stripes, fewer and fewer
        let deep = left * along(u, &[[0.0, 1.5], [2.0, 0.85], [6.0, 0.44], [40.0, 0.30], [130.0, 0.16]]);
        let lip = along(u, &[[0.0, 0.65], [1.0, 0.5], [5.0, 0.18], [6.0, 0.0]]);
        let ripples = along(u, &[[1.0, 0.10], [6.0, 0.22]]);
        let corners = [[-4.3, 0.0], [4.3, 0.0], [0.0, -4.3], [0.0, 4.3]].map(|q| px(f.cam, q[0], q[1], 0.0).0);
        let win = Cel::round(corners, 0.0);
        if win.w == 0 || win.h == 0 {
            return;
        }
        let plane = Plane::new(f.cam, 0.0);
        let (w, h) = (win.w as usize, win.h as usize);
        // no sand is further out than this, and no grain (squared)
        let far = (1.15 * front + 0.9) * (1.15 * front + 0.9);
        // how high it lies at each pixel (none: no sand), and the lone grains; from where to where on each row
        let mut high = vec![f32::NEG_INFINITY; w * h];
        let mut fine = vec![0.0f32; w * h];
        let mut rows = vec![(w, 0); h];
        let mut row = [[0.0; 2]; 2];
        for i in 0..w * h {
            // along a row the canvas goes by evenly
            if i % w == 0 {
                let y = win.y0 + (i / w) as i64;
                row = [plane.hit(win.x0, y), plane.hit(win.x0 + win.w, y)];
            }
            let x = (i % w) as f64 / w as f64;
            let at = [0, 1].map(|j| row[0][j] + (row[1][j] - row[0][j]) * x);
            // the ring's own axes are these two turned by an eighth
            if at[0].abs() + at[1].abs() > ROPES * SQRT_2 {
                continue;
            }
            let z = at[1] * 1.03 + 0.1;
            let r2 = at[0] * at[0] + z * z;
            if r2 > far {
                continue;
            }
            let Some(n) = cell(at) else { continue };
            let g = GROUND[n].map(f64::from);
            let r = r2.sqrt();
            let edge = front * (1.0 + 0.30 * g[0]);
            if r > edge {
                if g[4] < 0.10 * (1.0 - (r - edge) / 0.9) * left {
                    fine[i] = 2.0;
                    let row = &mut rows[i / w];
                    *row = (row.0.min(i % w), row.1.max(i % w + 1));
                }
                continue;
            }
            let k = (edge - r) / 0.42;
            let mut thick = (1.15 - r / 4.6).clamp(0.0, 1.0) * deep + lip * (1.0 - k * k).max(0.0);
            let [track, ridge] = self.tracks[n];
            if f64::from(track) <= t {
                thick -= 0.42;
            } else if f64::from(ridge) <= t {
                thick += 0.10;
            }
            let much = thick + 0.34 * g[2] + ripples * g[1];
            if much > 0.20 {
                high[i] = (0.5 * thick + 0.055 * g[1] + 0.05 * g[3]) as f32;
                fine[i] = g[3] as f32;
            } else if g[4] < 0.055 * left {
                fine[i] = 2.0;
            } else {
                continue;
            }
            let row = &mut rows[i / w];
            *row = (row.0.min(i % w), row.1.max(i % w + 1));
        }
        let light = Patches::new(f);
        for b in 0..h {
            // (it throws its shadow two rows down)
            let from = rows[b].0.min(rows[b.saturating_sub(2)].0);
            let to = rows[b].1.max(rows[b.saturating_sub(2)].1);
            for a in from..to {
                let i = b * w + a;
                let (x, y) = (win.x0 + a as i64, win.y0 + b as i64);
                let at = |a: usize, b: usize| f64::from(high[b * w + a]);
                let me = at(a, b);
                if me < -1.0 {
                    if fine[i] > 1.5 {
                        paint(arr, x, y, times(DUNE[3], light.at(x, y)));
                    } else if b >= 2 && at(a, b - 2) > -1.0 {
                        arr.px_mut(x as usize, y as usize).iter_mut().for_each(|v| *v *= 0.66);
                    }
                    continue;
                }
                let near = |a: usize, b: usize| Some(at(a, b)).filter(|v| *v > -1.0).unwrap_or(me - 0.05);
                let gx = (near((a + 1).min(w - 1), b) - near(a.saturating_sub(1), b)) / 2.0;
                let gy = (near(a, (b + 1).min(h - 1)) - near(a, b.saturating_sub(1))) / 2.0;
                let by = BAYER[(y % 4) as usize][(x % 4) as usize] - 0.5;
                let l = 0.52 + 7.0 * gx + 8.0 * gy + 0.55 * (f64::from(fine[i]) - 0.5);
                let q = (l * 4.0 + 0.4 * by).floor().clamp(0.0, 4.0) as usize;
                paint(arr, x, y, times(DUNE[q], light.at(x, y)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_piece_of_glass_hangs_in_the_air() {
        for i in 0..PIECES {
            assert!(piece(i, 0.0).is_some_and(|p| p.1 >= HIGH - 1e-9 && !p.3));
            assert!(piece(i, 3.0).is_none_or(|p| p.3 && p.1 == LIES));
        }
        let lie = (0..PIECES).filter(|&i| piece(i, 3.0).is_some()).count();
        assert!(lie > 30, "only {lie} stay in the ring");
    }

    #[test]
    fn a_ball_cuts_a_track_where_it_rolls() {
        let balls: Vec<[V3; 2]> = (0..60)
            .map(|i| [[-2.0 + 0.05 * f64::from(i), 0.5, 0.0], [2.0, -1.0, 0.5]])
            .collect();
        let d = Dunes::laid(&balls, 30.0);
        let at = |x: f64, z: f64| d.tracks[cell([x, z]).unwrap()];
        assert!(at(-2.0, 0.54)[0] < 0.1 && at(0.0, 0.54)[0] > 0.8);
        assert!(at(0.0, 0.54 + 0.47)[0].is_infinite() && at(0.0, 0.54 + 0.47)[1] > 0.8);
        // one in the air cuts none
        assert!(at(2.0, -1.0)[0].is_infinite());
    }
}
