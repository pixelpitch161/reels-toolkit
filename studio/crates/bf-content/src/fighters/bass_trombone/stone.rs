//! The stone kit of BASS TROMBONE: everything of its marble is a real solid, turned in space, lit from the upper left,
//! veined, inked round its edge and drawn pixel by pixel into the frame, so a falling gravestone is a falling
//! gravestone and not a picture of one.
//!
//! A [`Solid`] is convex: its faces are flat polygons in the world. A [`Block`] is any number of solids drawn together
//! (the leaves of a wreath, the parts of the giant): they hide each other pixel by pixel. What is under the floor is
//! hidden by the floor, so a stone that comes up out of the ground only has to start below it.

use bf_core::dmath;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{self, H, W};
use bf_picture::img::Img;
use bf_picture::raster::Frame;
use bf_picture::scene;
use bf_picture::shadows::proj_point;
use bf_picture::hull;

use super::vfx;

/// Sums of points and ways in the world.
pub mod v3 {
    use super::V3;

    pub fn add(a: V3, b: V3) -> V3 {
        std::array::from_fn(|c| a[c] + b[c])
    }

    pub fn sub(a: V3, b: V3) -> V3 {
        std::array::from_fn(|c| a[c] - b[c])
    }

    pub fn scale(a: V3, k: f64) -> V3 {
        a.map(|c| c * k)
    }

    pub fn dot(a: V3, b: V3) -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    pub fn cross(a: V3, b: V3) -> V3 {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    pub fn norm(a: V3) -> f64 {
        dot(a, a).sqrt()
    }

    pub fn unit(a: V3) -> V3 {
        scale(a, 1.0 / norm(a).max(1e-9))
    }
}

/// A point of the floor in the ring's frame.
pub type W2 = [f64; 2];

/// Its marble in moonlight: lit, middle, dark side, ink.
pub const LIT: V3 = [232.0, 255.0, 246.0];
pub const MID: V3 = [140.0, 184.0, 182.0];
pub const DARK: V3 = [62.0, 88.0, 102.0];
pub const INK: V3 = [18.0, 22.0, 36.0];

/// Where the light on the marble comes from: the upper left, a little from the front.
const LIGHT: V3 = [-0.38, 0.84, 0.39];

pub fn mix(a: V3, b: V3, u: f64) -> V3 {
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * u)
}

pub fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// `x` as a share of the way from `a` to `b`, 0 to 1.
pub fn part(a: f64, b: f64, x: f64) -> f64 {
    if b - a <= 1e-9 {
        return if x >= b { 1.0 } else { 0.0 };
    }
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}

/// Up past the mark and back to it: a stone that shoots out of the ground.
pub fn spring(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    let v = u - 1.0;
    1.0 + 2.6 * v * v * v + 1.6 * v * v
}

/// The marble's colour at brightness `v`, 0 (ink) to 1 (lit).
pub fn ramp(v: f64) -> V3 {
    let v = v.clamp(0.0, 1.0);
    if v < 0.25 {
        mix(INK, DARK, v / 0.25)
    } else if v < 0.62 {
        mix(DARK, MID, (v - 0.25) / 0.37)
    } else {
        mix(MID, LIT, (v - 0.62) / 0.38)
    }
}

/// The marble's own markings at a point of the stone `q`: a brightness to add, darker along its veins.
pub fn veins(q: V3, seed: u64) -> f64 {
    let s = (seed % 97) as f64 * 3.7;
    let warp = vfx::fbm3(q[0] * 0.9 + s, q[1] * 0.9, q[2] * 0.9 + 2.0 * s);
    let n = vfx::noise3(
        q[0] * 1.5 + 2.4 * warp + s,
        q[1] * 1.1 + 1.8 * warp,
        q[2] * 1.5 + 0.7 * s,
    );
    let line = (1.0 - (2.0 * n - 1.0).abs() * 7.0).max(0.0);
    0.07 * (warp - 0.5) - 0.17 * line * line
}

/// A place on a stone being drawn.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    /// Where on the stone, in its own axes.
    pub q: V3,
    /// Where in the world.
    pub w: V3,
    /// Which part of it ([`Face::part`]).
    pub part: u8,
    /// How much of the light its face gets, 0 to 1.
    pub kd: f64,
    /// The dither at this pixel, -0.5 to 0.5.
    pub dither: f64,
}

impl Spot {
    /// Its brightness as plain marble: the light, the veins, a dark foot, a lit edge where it is bevelled.
    pub fn bright(&self, seed: u64) -> f64 {
        let edge = if self.part == BEVEL { 0.2 } else { 0.0 };
        let foot = 0.16 * (1.0 - self.w[1] / 0.3).clamp(0.0, 1.0);
        0.2 + 0.66 * self.kd + edge + veins(self.q, seed) - foot
    }

    /// The marble at brightness `v`, in steps with a dithered edge.
    pub fn stone(&self, v: f64) -> V3 {
        let steps = 9.0;
        ramp(((v * steps + 0.9 * self.dither).round() / steps).clamp(0.06, 1.0))
    }

    /// `col` lit as the marble is at brightness `v`.
    pub fn painted(&self, col: V3, v: f64) -> V3 {
        let steps = 9.0;
        let v = ((v * steps + 0.9 * self.dither).round() / steps).clamp(0.1, 1.15);
        let k = 0.34 + 0.76 * v;
        col.map(|c| (c * k + 26.0 * (v - 0.8).max(0.0) * 5.0).min(255.0))
    }
}

/// The parts of a stone: a flat face, its bevel, its sides, and the face that carries a carving.
pub const FLAT: u8 = 0;
pub const BEVEL: u8 = 1;
pub const SIDE: u8 = 2;
pub const CARVED: u8 = 3;

/// A flat face in a stone's own axes.
#[derive(Clone, Debug)]
pub struct Face {
    pub pts: Vec<V3>,
    pub n: V3,
    pub part: u8,
}

/// Where a stone stands and how it is turned: its origin and its three axes in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub o: V3,
    pub x: V3,
    pub y: V3,
    pub z: V3,
}

impl Pose {
    /// Upright at the ring-frame point `at`, `y` up, facing along the ring-frame way `to` (its own z).
    pub fn upright(at: W2, y: f64, to: W2) -> Pose {
        let z = way3(to);
        let up = [0.0, 1.0, 0.0];
        Pose {
            o: scene::to_world(at[0], at[1], y),
            x: v3::cross(up, z),
            y: up,
            z,
        }
    }

    /// Tipped over its foot by `a` radians, the way it faces.
    pub fn tipped(self, a: f64) -> Pose {
        let (s, c) = (dmath::sin(a), dmath::cos(a));
        Pose {
            y: v3::add(v3::scale(self.y, c), v3::scale(self.z, s)),
            z: v3::sub(v3::scale(self.z, c), v3::scale(self.y, s)),
            ..self
        }
    }

    /// Turned about its own `y` by `a` radians.
    pub fn spun(self, a: f64) -> Pose {
        let (s, c) = (dmath::sin(a), dmath::cos(a));
        Pose {
            x: v3::sub(v3::scale(self.x, c), v3::scale(self.z, s)),
            z: v3::add(v3::scale(self.z, c), v3::scale(self.x, s)),
            ..self
        }
    }

    /// Turned about its own `z` (its face) by `a` radians, clockwise seen from the front.
    pub fn rolled(self, a: f64) -> Pose {
        let (s, c) = (dmath::sin(a), dmath::cos(a));
        Pose {
            x: v3::sub(v3::scale(self.x, c), v3::scale(self.y, s)),
            y: v3::add(v3::scale(self.y, c), v3::scale(self.x, s)),
            ..self
        }
    }

    /// Moved by `d` of its own axes.
    pub fn moved(self, d: V3) -> Pose {
        Pose {
            o: self.world(d),
            ..self
        }
    }

    pub fn world(&self, q: V3) -> V3 {
        std::array::from_fn(|c| self.o[c] + q[0] * self.x[c] + q[1] * self.y[c] + q[2] * self.z[c])
    }

    fn turn(&self, q: V3) -> V3 {
        std::array::from_fn(|c| q[0] * self.x[c] + q[1] * self.y[c] + q[2] * self.z[c])
    }

    fn own(&self, w: V3) -> V3 {
        let d = v3::sub(w, self.o);
        // (the axes are of unit length, or all of the size the stone is drawn at)
        let k = 1.0 / v3::dot(self.x, self.x).max(1e-9);
        [v3::dot(d, self.x) * k, v3::dot(d, self.y) * k, v3::dot(d, self.z) * k]
    }
}

/// A way on the floor in the ring's frame as a unit vector of the world.
pub fn way3(w: W2) -> V3 {
    v3::unit(scene::to_world(w[0], w[1], 0.0))
}

/// What a stone's surface looks like at a spot.
pub type Skin<'a> = Box<dyn Fn(&Spot) -> V3 + 'a>;

/// A convex stone somewhere in the world.
pub struct Solid<'a> {
    pub faces: Vec<Face>,
    pub pose: Pose,
    pub skin: Skin<'a>,
}

impl<'a> Solid<'a> {
    pub fn new(faces: Vec<Face>, pose: Pose, skin: Skin<'a>) -> Solid<'a> {
        Solid { faces, pose, skin }
    }

    /// Plain marble with the veins of `seed`.
    pub fn marble(faces: Vec<Face>, pose: Pose, seed: u64) -> Solid<'a> {
        Solid::new(faces, pose, Box::new(move |s: &Spot| s.stone(s.bright(seed))))
    }

    /// Its shadow on the floor from a light at `spot`.
    pub fn shadow(&self, spot: V3) -> Vec<(f64, f64)> {
        let pts: Vec<V3> = self
            .faces
            .iter()
            .flat_map(|f| f.pts.iter().map(|&q| self.pose.world(q)))
            .map(|w| [w[0], w[1].max(0.0), w[2]])
            .collect();
        if pts.iter().all(|w| w[1] < 0.02) {
            return Vec::new();
        }
        let on = proj_point(&pts, spot, 0.93);
        hull::convex_hull(&on).vertices.iter().map(|&i| on[i]).collect()
    }
}

// ------------------------------------------------------------------ shapes

/// A gravestone's outline, `w` wide and `h` tall with its foot at the bottom middle: straight sides and a round top.
/// `dome` is how much of its height is the round part, as a share of half its width.
pub fn grave(w: f64, h: f64, dome: f64) -> Vec<W2> {
    let (hw, top) = (0.5 * w, (0.5 * w * dome).min(0.8 * h));
    let mut out = vec![[-hw, 0.0], [hw, 0.0]];
    let n = 9;
    for i in 0..=n {
        let a = dmath::PI * f64::from(i) / f64::from(n);
        out.push([hw * dmath::cos(a), h - top + top * dmath::sin(a)]);
    }
    out
}

/// A circle's outline of `n` corners round (0, `cy`).
pub fn round(r: f64, n: usize, cy: f64) -> Vec<W2> {
    (0..n)
        .map(|i| {
            let a = dmath::TAU * (i as f64 + 0.5) / n as f64;
            [r * dmath::cos(a), cy + r * dmath::sin(a)]
        })
        .collect()
}

/// A plate cut to the convex outline `o` (in x and y, counter-clockwise), `th` thick behind its front (z from `-th` to
/// 0), its edges cut off by `bevel`. Its back carries the carving.
pub fn plate(o: &[W2], th: f64, bevel: f64) -> Vec<Face> {
    let n = o.len();
    let mid = [
        o.iter().map(|p| p[0]).sum::<f64>() / n as f64,
        o.iter().map(|p| p[1]).sum::<f64>() / n as f64,
    ];
    let inner: Vec<W2> = o
        .iter()
        .map(|p| {
            let d = [mid[0] - p[0], mid[1] - p[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-9);
            [p[0] + d[0] / l * bevel, p[1] + d[1] / l * bevel]
        })
        .collect();
    let at = |p: W2, z: f64| [p[0], p[1], z];
    let mut out = vec![
        Face {
            pts: inner.iter().map(|&p| at(p, 0.0)).collect(),
            n: [0.0, 0.0, 1.0],
            part: FLAT,
        },
        Face {
            pts: inner.iter().map(|&p| at(p, -th)).collect(),
            n: [0.0, 0.0, -1.0],
            part: CARVED,
        },
    ];
    for i in 0..n {
        let j = (i + 1) % n;
        let (a, b, c, d) = (o[i], o[j], inner[i], inner[j]);
        let e = [b[0] - a[0], b[1] - a[1]];
        let l = (e[0] * e[0] + e[1] * e[1]).sqrt();
        if l < 1e-9 {
            continue;
        }
        let side = [e[1] / l, -e[0] / l];
        let slant = std::f64::consts::FRAC_1_SQRT_2;
        out.push(Face {
            pts: vec![at(a, -bevel), at(b, -bevel), at(b, bevel - th), at(a, bevel - th)],
            n: [side[0], side[1], 0.0],
            part: SIDE,
        });
        for (z, zi, nz) in [(-bevel, 0.0, slant), (bevel - th, -th, -slant)] {
            out.push(Face {
                pts: vec![at(a, z), at(b, z), at(d, zi), at(c, zi)],
                n: [side[0] * slant, side[1] * slant, nz],
                part: BEVEL,
            });
        }
    }
    out
}

/// A drum: a round block standing on its flat end, `r` round and `h` tall from `y` 0 up, `n`-sided.
pub fn drum(r: f64, h: f64, n: usize, bevel: f64) -> Vec<Face> {
    // a plate lying on its back: its front (z) becomes the top
    plate(&round(r, n, 0.0), h, bevel)
        .into_iter()
        .map(|f| Face {
            pts: f.pts.iter().map(|p| [p[0], p[2] + h, -p[1]]).collect(),
            n: [f.n[0], f.n[2], -f.n[1]],
            part: f.part,
        })
        .collect()
}

/// A funnel standing on its narrow end: `r0` round at `y` 0, `r1` round at `y` `h`, `n`-sided; its top is flat.
pub fn funnel(r0: f64, r1: f64, h: f64, n: usize, bevel: f64) -> Vec<Face> {
    let at = |r: f64, i: usize, y: f64| {
        let a = dmath::TAU * i as f64 / n as f64;
        [r * dmath::cos(a), y, r * dmath::sin(a)]
    };
    let ring = |r: f64, y: f64| (0..n).map(|i| at(r, i, y)).collect::<Vec<V3>>();
    let slope = v3::unit([h, r0 - r1, 0.0]);
    let mut out = vec![
        Face {
            pts: ring(r1 - bevel, h),
            n: [0.0, 1.0, 0.0],
            part: FLAT,
        },
        Face {
            pts: ring(r0, 0.0),
            n: [0.0, -1.0, 0.0],
            part: SIDE,
        },
    ];
    for i in 0..n {
        let a = dmath::TAU * (i as f64 + 0.5) / n as f64;
        let (c, s) = (dmath::cos(a), dmath::sin(a));
        out.push(Face {
            pts: vec![at(r0, i, 0.0), at(r0, i + 1, 0.0), at(r1, i + 1, h - bevel), at(r1, i, h - bevel)],
            n: [slope[0] * c, slope[1], slope[0] * s],
            part: SIDE,
        });
        let k = std::f64::consts::FRAC_1_SQRT_2;
        out.push(Face {
            pts: vec![
                at(r1, i, h - bevel),
                at(r1, i + 1, h - bevel),
                at(r1 - bevel, i + 1, h),
                at(r1 - bevel, i, h),
            ],
            n: [k * c, k, k * s],
            part: BEVEL,
        });
    }
    out
}

/// A box of half sizes `s` round its middle, edges cut by `bevel`.
pub fn block(s: V3, bevel: f64) -> Vec<Face> {
    let o = [[-s[0], -s[1]], [s[0], -s[1]], [s[0], s[1]], [-s[0], s[1]]];
    let mut f = plate(&o, 2.0 * s[2], bevel);
    for face in &mut f {
        for p in &mut face.pts {
            p[2] += s[2];
        }
    }
    f
}

// ------------------------------------------------------------------ drawing

/// The pixels of a [`Block`]: colour, depth, and which solid.
pub struct Cut {
    x0: i64,
    y0: i64,
    w: usize,
    h: usize,
    rgb: Vec<V3>,
    z: Vec<f32>,
    id: Vec<u16>,
}

/// Solids drawn together.
#[derive(Default)]
pub struct Block<'a> {
    pub solids: Vec<Solid<'a>>,
}

impl<'a> Block<'a> {
    pub fn new() -> Block<'a> {
        Block { solids: Vec::new() }
    }

    pub fn add(&mut self, s: Solid<'a>) {
        self.solids.push(s);
    }

    /// Draws them into their own small picture, inked; `None` when nothing of them is on the screen.
    pub fn cut(&self, cam: &Cam) -> Option<Cut> {
        let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
        let mut faces: Vec<(usize, &Face, V3, Vec<vfx::P2>, V3)> = Vec::new();
        for (i, s) in self.solids.iter().enumerate() {
            for f in &s.faces {
                let n = v3::unit(s.pose.turn(f.n));
                let w: Vec<V3> = f.pts.iter().map(|&q| s.pose.world(q)).collect();
                if w.len() < 3 || v3::dot(n, v3::sub(cam.pos, w[0])) <= 0.0 {
                    continue;
                }
                let c = cam.to_cam(&w);
                if c.iter().any(|p| p[2] < cam.near) {
                    continue;
                }
                let sp = cam.proj(&c);
                for p in &sp {
                    lo = (lo.0.min(p.0), lo.1.min(p.1));
                    hi = (hi.0.max(p.0), hi.1.max(p.1));
                }
                faces.push((i, f, n, sp, w[0]));
            }
        }
        if faces.is_empty() {
            return None;
        }
        let x0 = (lo.0.floor() as i64 - 1).max(0);
        let y0 = (lo.1.floor() as i64 - 1).max(0);
        let x1 = (hi.0.ceil() as i64 + 2).min(W as i64);
        let y1 = (hi.1.ceil() as i64 + 2).min(H as i64);
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
        let mut cut = Cut {
            x0,
            y0,
            w,
            h,
            rgb: vec![[0.0; 3]; w * h],
            z: vec![f32::MAX; w * h],
            id: vec![0; w * h],
        };
        let light = v3::unit(LIGHT);
        for (i, f, n, sp, on) in &faces {
            let s = &self.solids[*i];
            let kd = v3::dot(*n, light).max(0.0);
            self.fill(cam, &mut cut, *i as u16 + 1, s, f.part, *n, kd, sp, *on);
        }
        cut.ink();
        Some(cut)
    }

    #[allow(clippy::too_many_arguments)]
    fn fill(
        &self,
        cam: &Cam,
        cut: &mut Cut,
        id: u16,
        s: &Solid<'_>,
        part: u8,
        n: V3,
        kd: f64,
        sp: &[vfx::P2],
        on: V3,
    ) {
        let area: f64 = (0..sp.len())
            .map(|i| {
                let (a, b) = (sp[i], sp[(i + 1) % sp.len()]);
                a.0 * b.1 - b.0 * a.1
            })
            .sum();
        if area.abs() < 1e-6 {
            return;
        }
        let way = area.signum();
        let num = v3::dot(n, v3::sub(on, cam.pos));
        let (mut ya, mut yb) = (f64::MAX, f64::MIN);
        for p in sp {
            (ya, yb) = (ya.min(p.1), yb.max(p.1));
        }
        let ya = (ya.floor() as i64).max(cut.y0);
        let yb = (yb.ceil() as i64).min(cut.y0 + cut.h as i64 - 1);
        for y in ya..=yb {
            let cy = y as f64 + 0.5;
            // the part of the row inside every edge
            let (mut xa, mut xb) = (cut.x0 as f64, (cut.x0 + cut.w as i64) as f64);
            let mut out = false;
            for i in 0..sp.len() {
                let (a, b) = (sp[i], sp[(i + 1) % sp.len()]);
                // inside: way * ((b - a) x (p - a)) >= 0
                let (ex, ey) = (b.0 - a.0, b.1 - a.1);
                let k = way * (ex * (cy - a.1) + ey * a.0);
                let m = -way * ey;
                if m.abs() < 1e-12 {
                    out |= k < -1e-9;
                } else if m > 0.0 {
                    xa = xa.max(-k / m);
                } else {
                    xb = xb.min(-k / m);
                }
            }
            if out {
                continue;
            }
            let ia = ((xa - 0.5 - 1e-6).ceil() as i64).max(cut.x0);
            let ib = ((xb - 0.5 + 1e-6).floor() as i64).min(cut.x0 + cut.w as i64 - 1);
            for x in ia..=ib {
                let (u, v) = ((x as f64 + 0.5 - cam.cx) / cam.f, -(cy - cam.cy) / cam.f);
                let ray: V3 = std::array::from_fn(|c| cam.m[0][c] * u + cam.m[1][c] * v + cam.m[2][c]);
                let den = v3::dot(n, ray);
                if den > -1e-9 {
                    continue;
                }
                let z = num / den;
                let at = (y - cut.y0) as usize * cut.w + (x - cut.x0) as usize;
                if z <= 0.0 || z as f32 >= cut.z[at] {
                    continue;
                }
                let wp: V3 = std::array::from_fn(|c| cam.pos[c] + ray[c] * z);
                let spot = Spot {
                    q: s.pose.own(wp),
                    w: wp,
                    part,
                    kd,
                    dither: config::bayer_full().px(x as usize, y as usize)[0] - 0.5,
                };
                cut.z[at] = z as f32;
                cut.id[at] = id;
                cut.rgb[at] = (s.skin)(&spot);
            }
        }
    }
}

impl Cut {
    /// Ink round every solid: its outline, and where one stands in front of another.
    fn ink(&mut self) {
        let (w, h) = (self.w as i64, self.h as i64);
        let mut lines: Vec<(usize, f64)> = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let at = (y * w + x) as usize;
                if self.id[at] == 0 {
                    continue;
                }
                let mut k: f64 = 0.0;
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= w || ny >= h {
                        continue;
                    }
                    let o = (ny * w + nx) as usize;
                    if self.id[o] == 0 {
                        k = 1.0;
                    } else if self.id[o] != self.id[at] && self.z[o] < self.z[at] {
                        k = k.max(0.72);
                    }
                }
                if k > 0.0 {
                    lines.push((at, k));
                }
            }
        }
        for (at, k) in lines {
            self.rgb[at] = mix(self.rgb[at], INK, k);
        }
    }

    fn each(&self, mut put: impl FnMut(usize, usize, V3, f32)) {
        for y in 0..self.h {
            for x in 0..self.w {
                let at = y * self.w + x;
                if self.id[at] != 0 {
                    put(
                        (self.x0 + x as i64) as usize,
                        (self.y0 + y as i64) as usize,
                        self.rgb[at],
                        self.z[at],
                    );
                }
            }
        }
    }

    /// Lays it into the frame where nothing nearer stands.
    pub fn into_frame(&self, fr: &mut Frame) {
        self.each(|x, y, c, z| {
            if z <= fr.dep.px(x, y)[0] + 0.004 {
                let d = fr.pil.px_mut(x, y);
                for ch in 0..3 {
                    d[ch] = c[ch].clamp(0.0, 255.0) as u8;
                }
                fr.dep.px_mut(x, y)[0] = z;
            }
        });
    }

    /// Lays it over a picture where nothing nearer stands.
    pub fn over(&self, arr: &mut Img<f32>, depth: &mut Img<f32>) {
        self.each(|x, y, c, z| {
            if z <= depth.px(x, y)[0] + 0.004 {
                let d = arr.px_mut(x, y);
                for ch in 0..3 {
                    d[ch] = c[ch] as f32;
                }
                depth.px_mut(x, y)[0] = z;
            }
        });
    }

    /// Lays it on the floor's picture, which has no depth: what is under the canvas is hidden where the canvas is in
    /// front of it, and so is what is under the `ground`. `k` is how much it is lit (1 as cut).
    pub fn behind(&self, arr: &mut Img<f32>, cam: &Cam, k: f64, ground: f64) {
        self.each(|x, y, c, z| {
            let (u, v) = ((x as f64 + 0.5 - cam.cx) / cam.f, -(y as f64 + 0.5 - cam.cy) / cam.f);
            let ray: V3 = std::array::from_fn(|c| cam.m[0][c] * u + cam.m[1][c] * v + cam.m[2][c]);
            if cam.pos[1] + ray[1] * f64::from(z) < ground {
                return;
            }
            if ray[1] < -1e-9 {
                let floor = -cam.pos[1] / ray[1];
                let (sx, sz) = scene::to_ring(cam.pos[0] + ray[0] * floor, cam.pos[2] + ray[2] * floor);
                if sx.abs() <= scene::AP && sz.abs() <= scene::AP && f64::from(z) > floor + 0.004 {
                    return;
                }
            }
            let d = arr.px_mut(x, y);
            for ch in 0..3 {
                d[ch] = (c[ch] * k) as f32;
            }
        });
    }
}

/// The seed of piece `i` of something.
pub fn seed(of: u64, i: usize) -> u64 {
    of.wrapping_mul(31).wrapping_add(i as u64 * 7)
}
