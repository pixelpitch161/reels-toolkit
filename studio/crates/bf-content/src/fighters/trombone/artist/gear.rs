//! What the Artist wears and holds: a flat crimson beret, and one giant paintbrush. The brush's handle is the trombone's
//! slide: two thin inner tubes, the thicker outer slide over them with its bend at the back, then a white ferrule, a brown
//! band and a fat head of bristles in the colour it paints with next.

use bf_core::dmath;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::raster::Frame;
use bf_picture::scene::to_world;

use super::kit::{P2, W2, dirv, mix};
use super::mesh::{Kind, Mesh, Pose, Sheet, Turn};
use super::paint::INK;

const BRASS: V3 = [250.0, 196.0, 62.0];
const NICKEL: V3 = [232.0, 236.0, 246.0];
const FERRULE: V3 = [240.0, 244.0, 255.0];
const BAND: V3 = [120.0, 74.0, 46.0];
/// Half the distance between the slide's two tubes.
const TUBES: f64 = 0.17;
/// How long the brush's head is from the ferrule to the bristles' tips, at size 1.
pub(super) const HEAD: f64 = 1.02;

/// The brush, as it is held.
#[derive(Clone, Copy, Debug)]
pub(super) struct Brush {
    /// The hand that holds it (ring frame, height): over the ball.
    pub(super) at: W2,
    pub(super) h: f64,
    /// Which way the bristles point (ring frame), how far their tips and the bend are from the hand.
    pub(super) th: f64,
    pub(super) tip: f64,
    pub(super) butt: f64,
    /// How much lower the tips are than the hand, for every unit out.
    pub(super) dip: f64,
    /// The head's size, and its paint.
    pub(super) head: f64,
    pub(super) col: V3,
}

impl Brush {
    /// The place `r` out from the hand toward the bristles, `n` across, `u` over it.
    fn at(&self, r: f64, n: f64, u: f64) -> V3 {
        let d = dirv(self.th);
        let q = [self.at[0] + d[0] * r - d[1] * n, self.at[1] + d[1] * r + d[0] * n];
        to_world(q[0], q[1], (self.h - self.dip * r + u).max(0.04))
    }

    /// The bristles' tips in the ring, and how high they are.
    pub(super) fn tips(&self) -> (W2, f64) {
        let d = dirv(self.th);
        (
            [self.at[0] + d[0] * self.tip, self.at[1] + d[1] * self.tip],
            (self.h - self.dip * self.tip).max(0.04),
        )
    }

    /// The bend's end, and how high it is.
    pub(super) fn bend(&self) -> (W2, f64) {
        let d = dirv(self.th);
        (
            [self.at[0] - d[0] * self.butt, self.at[1] - d[1] * self.butt],
            (self.h + self.dip * self.butt).max(0.04),
        )
    }

    /// Its solid.
    fn mesh(&self) -> Mesh {
        let mut m = Mesh::new();
        let k = self.head;
        let foot = self.tip - HEAD * k;
        let back = -self.butt;
        // the outer slide, as long as it always is; when it is out, the inner tubes show
        let outer = (back + 1.75).min(foot - 0.1);
        for s in [-TUBES, TUBES] {
            m.tube(
                &[self.at(outer - 0.3, s, 0.0), self.at(foot + 0.05, s, 0.0)],
                0.052,
                NICKEL,
                Kind::Gloss,
                6,
            );
            m.tube(
                &[self.at(back + 0.1, s, 0.0), self.at(outer, s, 0.0)],
                0.088,
                BRASS,
                Kind::Gloss,
                6,
            );
        }
        // the bend, and the braces
        let bend: Vec<V3> = (0..=6)
            .map(|i| {
                let a = dmath::PI * (f64::from(i) / 6.0 - 0.5);
                self.at(back + 0.12 - 0.2 * dmath::cos(a), TUBES * 1.05 * dmath::sin(a), 0.0)
            })
            .collect();
        m.tube(&bend, 0.1, BRASS, Kind::Gloss, 6);
        for (r, col) in [(outer - 0.12, BRASS), (foot - 0.16, NICKEL)] {
            m.tube(
                &[self.at(r, -TUBES, 0.0), self.at(r, TUBES, 0.0)],
                0.06,
                col,
                Kind::Gloss,
                5,
            );
        }
        // the ferrule, the band, the bristles: wider and wider, then in to the tips
        let slab = |m: &mut Mesh, a: (f64, f64, f64), b: (f64, f64, f64), n: (f64, f64), col: V3, kind: Kind| {
            // (from r, half as wide, half as high, to the same; `n`: which part of the width)
            let ring = |q: (f64, f64, f64)| {
                [(n.0, -1.0), (n.1, -1.0), (n.1, 1.0), (n.0, 1.0)]
                    .map(|(x, y)| self.at(foot + q.0 * k, x * q.1 * k, y * q.2 * k))
            };
            let (p, q) = (ring(a), ring(b));
            for i in 0..4 {
                let j = (i + 1) % 4;
                m.face(&[p[i], p[j], q[j], q[i]], col, kind, true);
            }
            m.face(&p, col, kind, true);
            m.face(&q, col, kind, true);
        };
        let whole = (-1.0, 1.0);
        slab(
            &mut m,
            (0.0, 0.2, 0.11),
            (0.27, 0.36, 0.18),
            whole,
            FERRULE,
            Kind::Gloss,
        );
        slab(
            &mut m,
            (0.27, 0.375, 0.19),
            (0.44, 0.41, 0.21),
            whole,
            BAND,
            Kind::Matte,
        );
        const LOCKS: usize = 5;
        let tips = [0.9, 1.0, 1.05, 0.98, 0.88];
        for (i, tip) in tips.iter().enumerate() {
            let n = |i: usize| 2.0 * i as f64 / LOCKS as f64 - 1.0;
            let col = if i % 2 == 0 {
                self.col
            } else {
                self.col.map(|v| 0.86 * v)
            };
            let n = (n(i), n(i + 1));
            slab(&mut m, (0.43, 0.42, 0.22), (0.72, 0.46, 0.24), n, col, Kind::Matte);
            slab(&mut m, (0.72, 0.46, 0.24), (HEAD * tip, 0.3, 0.09), n, col, Kind::Matte);
        }
        m
    }

    /// Paints it on `sheet`.
    pub(super) fn onto(&self, cam: &Cam, sheet: &mut Sheet) {
        sheet.draw(
            cam,
            &self.mesh(),
            &Pose::new([0.0; 3], Turn::about([0.0, 1.0, 0.0], 0.0), 1.0),
            1,
            None,
        );
    }

    /// Its shadow on the floor: every pixel darker by `k`.
    pub(super) fn shadow(&self, cam: &Cam, arr: &mut Img<f32>, k: f64) {
        let d = dirv(self.th);
        let low = |r: f64, n: f64| {
            // the lamp hangs over the ring's middle, a little toward the back
            let (x, y) = (self.at[0] + d[0] * r - d[1] * n, self.at[1] + d[1] * r + d[0] * n);
            let off = 0.12 * self.h;
            super::kit::px(cam, [x + off, y + off], 0.0)
        };
        let h = self.head;
        let foot = self.tip - HEAD * h;
        let mut seen = vec![false; W * H];
        let mut dark = |pts: &[P2]| {
            super::kit::spans(pts, |x, y| {
                if x >= 0 && y >= 0 && x < W as i64 && y < H as i64 {
                    seen[y as usize * W + x as usize] = true;
                }
            });
        };
        for s in [-TUBES, TUBES] {
            dark(&[
                low(-self.butt, s - 0.07),
                low(foot, s - 0.07),
                low(foot, s + 0.07),
                low(-self.butt, s + 0.07),
            ]);
        }
        dark(&[
            low(-self.butt - 0.06, -TUBES),
            low(-self.butt + 0.08, -TUBES),
            low(-self.butt + 0.08, TUBES),
            low(-self.butt - 0.06, TUBES),
        ]);
        dark(&[
            low(foot, -0.2 * h),
            low(foot + 0.44 * h, -0.42 * h),
            low(foot + 0.72 * h, -0.46 * h),
            low(self.tip, -0.26 * h),
            low(self.tip, 0.26 * h),
            low(foot + 0.72 * h, 0.46 * h),
            low(foot + 0.44 * h, 0.42 * h),
            low(foot, 0.2 * h),
        ]);
        for (i, _) in seen.iter().enumerate().filter(|(_, s)| **s) {
            super::kit::dim(arr, (i % W) as i64, (i / W) as i64, k);
        }
    }
}

/// Which pixels a sheet covers in front of what `depth` says is there.
pub(super) fn covers(sheet: &Sheet, depth: &Img<f32>) -> Vec<usize> {
    let mut fr = Frame::new([1.0, 2.0, 3.0]);
    fr.dep.data.copy_from_slice(&depth.data);
    let was = fr.pil.data.clone();
    sheet.lay(&mut fr);
    (0..W * H)
        .filter(|&i| fr.pil.data[3 * i..3 * i + 3] != was[3 * i..3 * i + 3])
        .collect()
}

// ------------------------------------------------------------------ the beret

const CRIMSON: V3 = [220.0, 30.0, 66.0];
const CRIMSON_LIT: V3 = [255.0, 92.0, 116.0];
const CRIMSON_EDGE: V3 = [255.0, 176.0, 184.0];
const CRIMSON_DARK: V3 = [150.0, 16.0, 48.0];
const RIM: V3 = [70.0, 14.0, 38.0];

/// The beret on a ball.
#[derive(Clone, Copy, Debug)]
pub(super) struct Beret {
    /// The middle of its rim on the picture; how it is turned (radians); its size; how flat it is squashed (1: not); which
    /// side it hangs to (+1 right).
    pub(super) at: P2,
    pub(super) th: f64,
    pub(super) k: f64,
    pub(super) flat: f64,
    pub(super) side: f64,
}

impl Beret {
    /// Its pixels.
    pub(super) fn pixels(&self) -> Vec<(i64, i64, V3)> {
        // a floppy pancake that hangs over one side, its rim, its stalk
        const CLOTH: [P2; 13] = [
            (-13.0, 1.0),
            (-15.0, -4.0),
            (-13.0, -9.0),
            (-6.0, -12.5),
            (4.0, -13.5),
            (14.0, -12.0),
            (22.0, -8.0),
            (26.0, -2.5),
            (24.5, 2.5),
            (19.0, 4.0),
            (14.0, 1.5),
            (6.0, -1.0),
            (-5.0, -1.0),
        ];
        let (co, si) = (dmath::cos(self.th), dmath::sin(self.th));
        let at = |x: f64, y: f64| -> P2 {
            let (x, y) = (x * self.side * self.k, y * self.k * self.flat);
            (self.at.0 + x * co - y * si, self.at.1 + x * si + y * co)
        };
        let poly: Vec<P2> = CLOTH.iter().map(|&(x, y)| at(x, y)).collect();
        let mut cloth = std::collections::BTreeSet::new();
        super::kit::spans(&poly, |x, y| {
            cloth.insert((x, y));
        });
        let mut out: Vec<(i64, i64, V3)> = Vec::new();
        for &(x, y) in &cloth {
            for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if !cloth.contains(&(x + d.0, y + d.1)) {
                    out.push((x + d.0, y + d.1, INK));
                }
            }
        }
        for &(x, y) in &cloth {
            let up = |n: i64| !cloth.contains(&(x, y - n));
            let down = |n: i64| !cloth.contains(&(x, y + n));
            let col = if up(1) {
                CRIMSON_EDGE
            } else if up(2) || up(3) {
                CRIMSON_LIT
            } else if down(1) || down(2) || down(3) {
                CRIMSON_DARK
            } else {
                CRIMSON
            };
            out.push((x, y, col));
        }
        // the stalk
        let (a, b) = (at(3.0, -13.0), at(4.5, -17.0));
        super::kit::along(a, b, 2.6, |x, y, _, _| out.push((x, y, INK)));
        // the rim, a band across the brow
        for (w, col) in [(4.6, INK), (2.4, RIM)] {
            for i in 0..8 {
                let q = |i: f64| {
                    let u = i / 8.0 * 2.0 - 1.0;
                    at(13.5 * u, 2.6 - 3.4 * (1.0 - u * u))
                };
                super::kit::along(q(f64::from(i)), q(f64::from(i) + 1.0), w * self.k, |x, y, _, _| {
                    out.push((x, y, col));
                });
            }
        }
        out.retain(|&(x, y, _)| x >= 0 && y >= 0 && x < W as i64 && y < H as i64);
        out
    }

    /// Straight on a picture.
    pub(super) fn draw(&self, arr: &mut Img<f32>) {
        for (x, y, col) in self.pixels() {
            super::kit::put(arr, x, y, col, 1.0);
        }
    }

    /// In the ring, `z` deep.
    pub(super) fn lay(&self, fr: &mut Frame, z: f64) {
        for (x, y, col) in self.pixels() {
            let i = y as usize * W + x as usize;
            if z as f32 <= fr.dep.data[i] + 0.02 {
                fr.pil.data[3 * i..3 * i + 3].copy_from_slice(&col.map(|v| v as u8));
                fr.dep.data[i] = z as f32;
            }
        }
    }
}

/// The colour a bristle has halfway between two paints.
pub(super) fn dipped(a: V3, b: V3, u: f64) -> V3 {
    if u < 0.5 { a } else { mix(a, b, 1.0) }
}
