//! The years the enemy loses, on the canvas: every hit on it knocks sand out of it, grain by grain. Where many lie it is
//! a heap, elsewhere single grains; balls that roll through push them aside. The grains are laid once for the whole
//! fight ([`Dust::laid`]) and looked up by time.
//!
//! Points are `[x, z]`: across the screen and down it toward the camera.

use std::sync::LazyLock;

use bf_core::dmath::{self, PI};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::raster::Frame;

use super::cel::{lamp, paint, set, times};
use super::kit::{px, ring, ss, xz};
use super::vfx::{noise3, rnd};
use bf_picture::look::FrameCtx;

/// Grains for each point of damage (of the enemy's hundred), and the most of one hit.
const GRAINS: f64 = 14.0;
const MOST: usize = 260;
/// A heap's size: at least, more for each point of damage, at most.
const HEAP: [f64; 3] = [0.10, 0.022, 0.30];
/// Seconds a grain falls, at least and at most.
const FALL: [f64; 2] = [0.16, 0.40];
/// A rolling ball pushes the grains this far from its foot, once it rolls this fast.
const FOOT: f64 = 0.30;
const ROLLS: f64 = 0.7;
/// They stay on the canvas: this far out on the ring's own axes.
const EDGE: f64 = 2.92;
/// Heaps nearer than this to each other are one, and there are never more.
const NEAR: f64 = 0.25;
const HEAPS: usize = 24;
/// Where at least this many grains lie over each other they are a heap.
const DEEP: f64 = 3.0;

/// Seconds in which what is taken goes, grain by grain.
const TAKEN: f64 = 0.35;

/// Its colours, lit to dark.
pub(super) const SAND: [V3; 3] = [[246.0, 226.0, 180.0], [208.0, 174.0, 120.0], [138.0, 106.0, 90.0]];
const GLINT: V3 = [255.0, 250.0, 232.0];

/// One hit: when, where the enemy stood, how much it took (of a hundred).
#[derive(Clone, Copy, Debug)]
pub(super) struct Knock {
    pub t: f64,
    pub at: [f64; 2],
    pub dmg: f64,
}

/// One grain: which hit knocked it out, when, where it lies from when on, and when it is taken off the canvas.
#[derive(Clone, Debug)]
struct Grain {
    knock: usize,
    born: f64,
    /// Where on the ball it left, and how high that was.
    from: [f64; 3],
    lies: Vec<(f64, [f32; 2])>,
    gone: f64,
}

/// A heap: the middle of it, how far it reaches, how many grains it has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Heap {
    pub at: [f64; 2],
    pub r: f64,
    pub grains: usize,
}

/// All of a fight's dust.
#[derive(Clone, Debug, Default)]
pub(super) struct Dust {
    knocks: usize,
    grains: Vec<Grain>,
    /// The enemy's own colour, which a few of them have.
    col: V3,
}

/// `at` on the canvas, inside the ropes.
fn inside(at: [f64; 2]) -> [f64; 2] {
    let r = ring(at[0], at[1]);
    xz(r.map(|v| v.clamp(-EDGE, EDGE)))
}

impl Dust {
    /// Lays the dust of `knocks` (in time order); at each of `taken` all that lies there goes. `balls` are both balls'
    /// places `[x, z, height over the canvas]`, frame by frame from `t0` on, `fps` a second.
    pub fn laid(knocks: &[Knock], taken: &[f64], balls: &[[V3; 2]], (t0, fps): (f64, f64), col: V3) -> Dust {
        let mut grains = Vec::new();
        for (k, q) in knocks.iter().enumerate() {
            let r = (HEAP[0] + HEAP[1] * q.dmg).min(HEAP[2]);
            let n = ((q.dmg * GRAINS).round() as usize).clamp(3, MOST);
            for i in 0..n {
                let g = |j: u64| rnd(1000 + k as u64, i as u64 * 8 + j);
                let a = 2.0 * PI * g(0);
                // most in the heap, some all over
                let far = if g(1) < 0.72 {
                    r * g(2).sqrt()
                } else {
                    r + (0.9 - r) * g(2) * g(3)
                };
                let lie = inside([
                    q.at[0] + far * dmath::cos(a),
                    q.at[1] + 0.12 + 0.8 * far * dmath::sin(a),
                ]);
                let b = 2.0 * PI * g(4);
                let from = [
                    q.at[0] + 0.5 * dmath::cos(b),
                    q.at[1] + 0.25 * dmath::sin(b) + 0.2,
                    0.35 + 0.75 * g(5),
                ];
                let born = q.t + 0.10 * g(6);
                let lands = born + FALL[0] + (FALL[1] - FALL[0]) * g(7);
                grains.push(Grain {
                    knock: k,
                    born,
                    from,
                    lies: vec![(lands, lie.map(|v| v as f32))],
                    gone: taken
                        .iter()
                        .find(|&&t| t > lands)
                        .map_or(f64::INFINITY, |t| t + TAKEN * g(0)),
                });
            }
        }
        let mut dust = Dust {
            knocks: knocks.len(),
            grains,
            col,
        };
        for i in 1..balls.len() {
            let t = t0 + i as f64 / fps;
            for (now, was) in balls[i].iter().zip(&balls[i - 1]) {
                dust.roll(t, *now, *was, fps);
            }
        }
        dust
    }

    /// A ball rolls from `was` to `now` by `t`.
    fn roll(&mut self, t: f64, now: V3, was: V3, fps: f64) {
        let way = [now[0] - was[0], now[1] - was[1]];
        let gone = (way[0] * way[0] + way[1] * way[1]).sqrt();
        if gone * fps < ROLLS || gone > 1.0 || now[2] > 0.06 {
            return;
        }
        for (i, g) in self.grains.iter_mut().enumerate() {
            let Some(&(lands, at)) = g.lies.last() else { continue };
            if lands > t || t > g.gone {
                continue;
            }
            let d = [f64::from(at[0]) - now[0], f64::from(at[1]) - now[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
            if l < FOOT {
                // aside, and a little along
                let turn = if way[0] * d[1] - way[1] * d[0] < 0.0 { -1.0 } else { 1.0 };
                let by = |j: u64| rnd(77 + j, i as u64 * 512 + g.lies.len() as u64);
                let r = FOOT * (1.0 + 0.9 * by(0) * by(1));
                let side = [-way[1] / gone * turn, way[0] / gone * turn];
                let ahead = 0.35 * (d[0] * way[0] + d[1] * way[1]) / gone + 0.22 * (by(2) - 0.5);
                let to = inside([
                    now[0] + side[0] * r + way[0] / gone * ahead,
                    now[1] + side[1] * r + way[1] / gone * ahead,
                ]);
                g.lies.push((t, to.map(|v| v as f32)));
            }
        }
    }

    /// Where the grains that lie at `t` are, and which each is.
    fn lying(&self, t: f64) -> impl Iterator<Item = (usize, [f64; 2])> + '_ {
        self.grains.iter().enumerate().filter_map(move |(i, g)| {
            let n = g.lies.partition_point(|l| l.0 <= t);
            (n > 0 && t < g.gone).then(|| (i, g.lies[n - 1].1.map(f64::from)))
        })
    }

    /// The heaps on the canvas at `t`, the biggest first (for the specials that use the sand).
    pub fn heaps(&self, t: f64) -> Vec<Heap> {
        let mut sums = vec![[0.0; 3]; self.knocks];
        for (i, at) in self.lying(t) {
            let s = &mut sums[self.grains[i].knock];
            *s = [s[0] + at[0], s[1] + at[1], s[2] + 1.0];
        }
        let mut out: Vec<[f64; 3]> = Vec::new();
        for s in sums.into_iter().filter(|s| s[2] > 5.0) {
            let near = out.iter_mut().find(|o| {
                let d = [o[0] / o[2] - s[0] / s[2], o[1] / o[2] - s[1] / s[2]];
                d[0] * d[0] + d[1] * d[1] < NEAR * NEAR
            });
            match near {
                Some(o) => *o = [o[0] + s[0], o[1] + s[1], o[2] + s[2]],
                None => out.push(s),
            }
        }
        out.sort_by(|a, b| b[2].total_cmp(&a[2]));
        out.truncate(HEAPS);
        out.into_iter()
            .map(|o| Heap {
                at: [o[0] / o[2], o[1] / o[2]],
                r: (HEAP[0] + HEAP[1] * o[2] / GRAINS).min(HEAP[2]),
                grains: o[2] as usize,
            })
            .collect()
    }

    /// The grains that are taken at `t`: where each lay, and when it goes.
    pub fn taken(&self, t: f64) -> Vec<([f64; 2], f64)> {
        let goes = |g: &&Grain| g.gone >= t && g.gone <= t + TAKEN;
        let last = |g: &Grain| Some((g.lies.last()?.1.map(f64::from), g.gone));
        self.grains.iter().filter(goes).filter_map(last).collect()
    }

    /// The colour of grain `i`, half lit.
    fn colour(&self, i: usize) -> V3 {
        let g = rnd(78, i as u64);
        if g > 0.965 {
            self.col
        } else if g > 0.93 {
            GLINT
        } else if g > 0.45 {
            SAND[0]
        } else {
            SAND[1]
        }
    }

    /// Draws what lies at `t` on the canvas.
    pub fn draw(&self, f: &FrameCtx<'_>, t: f64, arr: &mut Img<f32>) {
        let mut much = vec![0f32; W * H];
        let mut lone = Vec::new();
        let (mut top, mut foot) = (H as i64, 0);
        for (i, at) in self.lying(t) {
            let c = px(f.cam, at[0], at[1], 0.0).0;
            let (x, y) = (c.0.floor() as i64, c.1.floor() as i64);
            if x < 4 || y < 4 || x > W as i64 - 5 || y > H as i64 - 5 {
                continue;
            }
            for dy in -3..=3i64 {
                for dx in -4..=4i64 {
                    let q = 1.0 - (dx * dx) as f64 / 20.0 - (dy * dy) as f64 / 12.0;
                    if q > 0.0 {
                        much[((y + dy) * W as i64 + x + dx) as usize] += (q * q) as f32;
                    }
                }
            }
            (top, foot) = (top.min(y - 4), foot.max(y + 4));
            lone.push((i, x, y, at));
        }
        if lone.is_empty() {
            return;
        }
        // the light, once for every patch of the canvas
        let light = Patches::new(f);
        let at = |x: i64, y: i64| f64::from(much[(y * W as i64 + x) as usize]);
        let deep = |x: i64, y: i64| {
            let edge = 0.5 * noise3(x as f64 / 3.0, y as f64 / 3.0, 4.0) + 0.5 * rnd(80, (y * W as i64 + x) as u64);
            at(x, y) > DEEP + 1.6 * edge
        };
        for y in top..=foot {
            for x in 4..W as i64 - 4 {
                if at(x, y) <= DEEP {
                    // its shadow
                    if at(x - 1, y - 1) > DEEP && deep(x - 1, y - 1) {
                        dim(arr, x, y, 0.62);
                    }
                    continue;
                }
                if !deep(x, y) {
                    continue;
                }
                let g = rnd(79, (y * W as i64 + x) as u64);
                let slope = (at(x + 1, y) - at(x - 1, y)) + 1.2 * (at(x, y + 1) - at(x, y - 1));
                let l = 0.54 + 0.055 * slope + 0.46 * (g - 0.5);
                let c = if g > 0.97 {
                    self.col
                } else if l > 0.60 {
                    SAND[0]
                } else if l > 0.30 {
                    SAND[1]
                } else {
                    SAND[2]
                };
                paint(arr, x, y, times(c, light.at(x, y)));
            }
        }
        for (i, x, y, _) in lone {
            if !deep(x, y) {
                dim(arr, x, y + 1, 0.74);
                paint(arr, x, y, times(self.colour(i), light.at(x, y)));
            }
        }
    }

    /// Whether any falls at `t`.
    pub fn falls(&self, t: f64) -> bool {
        self.grains.iter().any(|g| g.born <= t && t < g.lies[0].0)
    }

    /// Draws what falls at `t`, `z` deep.
    pub fn fall(&self, cam: &Cam, light: V3, t: f64, fr: &mut Frame, z: f64) {
        for (i, g) in self.grains.iter().enumerate() {
            let lands = g.lies[0].0;
            if t < g.born || t >= lands {
                continue;
            }
            let u = (t - g.born) / (lands - g.born);
            let to = g.lies[0].1.map(f64::from);
            let h = g.from[2] * (1.0 - u * u) + 0.55 * u * (1.0 - u);
            let c = px(
                cam,
                g.from[0] + (to[0] - g.from[0]) * u,
                g.from[1] + (to[1] - g.from[1]) * u,
                h,
            )
            .0;
            let col = times(self.colour(i), light);
            let (x, y) = (c.0.floor() as i64, c.1.floor() as i64);
            set(fr, x, y, col, z);
            if i % 3 == 0 {
                set(fr, x, y - 1, col, z);
            }
        }
    }
}

fn dim(arr: &mut Img<f32>, x: i64, y: i64, k: f32) {
    if (0..W as i64).contains(&x) && (0..H as i64).contains(&y) {
        arr.px_mut(x as usize, y as usize).iter_mut().for_each(|v| *v *= k);
    }
}

/// The light on the canvas, patch by patch.
pub(super) struct Patches {
    lit: Vec<V3>,
}

/// A patch's side in pixels, and how many there are across.
const PATCH: usize = 30;
const ACROSS: usize = W / PATCH + 1;
/// How far a pixel of a patch is from its light to the next one's.
static BETWEEN: LazyLock<[f64; PATCH]> =
    LazyLock::new(|| std::array::from_fn(|i| ss(0.0, 1.0, i as f64 / PATCH as f64)));

impl Patches {
    pub fn new(f: &FrameCtx<'_>) -> Patches {
        let xs: Vec<f64> = (0..ACROSS).map(|x| (x * PATCH) as f64).collect();
        let mut lit = Vec::new();
        for y in 0..=H / PATCH + 1 {
            let (gx, gz, _) = f.cam.ground_hit(&xs, &[(y * PATCH) as f64; ACROSS], 0.0);
            lit.extend((0..ACROSS).map(|i| lamp(f, [gx[i].clamp(-4.5, 4.5), gz[i].clamp(-4.5, 4.5), 0.05])));
        }
        Patches { lit }
    }

    pub fn at(&self, x: i64, y: i64) -> V3 {
        let (x, y) = (x as usize, y as usize);
        let (i, j) = (x / PATCH, y / PATCH);
        let (u, v) = (BETWEEN[x % PATCH], BETWEEN[y % PATCH]);
        let q = |a: usize, b: usize| self.lit[b * ACROSS + a.min(ACROSS - 1)];
        std::array::from_fn(|c| {
            (q(i, j)[c] * (1.0 - u) + q(i + 1, j)[c] * u) * (1.0 - v)
                + (q(i, j + 1)[c] * (1.0 - u) + q(i + 1, j + 1)[c] * u) * v
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some() -> (Vec<Knock>, Vec<[V3; 2]>) {
        let knocks = (0..40)
            .map(|i| Knock {
                t: 1.0 + 0.2 * f64::from(i),
                at: [3.6 - 0.18 * f64::from(i), 0.3],
                dmg: if i % 5 == 0 { 13.0 } else { 2.0 },
            })
            .collect();
        // one ball far away in the air, one that rolls through the middle at the end
        let balls = (0..600)
            .map(|i| {
                [
                    [0.0, 0.0, 1.0],
                    [-3.0 + 0.1 * f64::from((i - 480).clamp(0, 60)), 0.3, 0.0],
                ]
            })
            .collect();
        (knocks, balls)
    }

    #[test]
    fn the_sand_stays_inside_the_ropes_and_in_few_heaps() {
        let (knocks, balls) = some();
        let dust = Dust::laid(&knocks, &[], &balls, (0.0, 30.0), [0.0; 3]);
        for t in [2.0, 9.0, 18.0, 30.0] {
            for (_, at) in dust.lying(t) {
                let r = ring(at[0], at[1]);
                assert!(r[0].abs() <= EDGE + 1e-3 && r[1].abs() <= EDGE + 1e-3, "{at:?}");
            }
            let heaps = dust.heaps(t);
            assert!(!heaps.is_empty() && heaps.len() <= HEAPS);
            assert!(heaps.windows(2).all(|h| h[0].grains >= h[1].grains));
        }
        assert_eq!(dust.lying(0.9).count(), 0);
    }

    #[test]
    fn a_ball_pushes_it_aside_and_what_is_taken_is_gone() {
        let (knocks, balls) = some();
        let near = |d: &Dust, t: f64| {
            d.lying(t)
                .filter(|(_, at)| at[1] > 0.1 && at[1] < 0.5 && at[0].abs() < 2.0)
                .count()
        };
        let dust = Dust::laid(&knocks, &[], &balls, (0.0, 30.0), [0.0; 3]);
        assert!(near(&dust, 19.0) * 4 < near(&dust, 15.0));
        let dust = Dust::laid(&knocks, &[12.0], &balls, (0.0, 30.0), [0.0; 3]);
        assert!(dust.lying(11.9).count() > 100);
        assert_eq!(dust.lying(12.0 + TAKEN).count(), 0);
    }
}
