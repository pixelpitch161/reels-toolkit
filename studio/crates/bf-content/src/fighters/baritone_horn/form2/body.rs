//! Solid things in the ring, as pixel art: a body is put together out of soft blobs, rods and boxes ([`Part`]) that melt into each other
//! where they belong together, and looked at through the ring's own camera, one ray a pixel ([`Shot`]). Every surface has a few flat
//! tones, the light comes from the top left, a pixel of ink goes round it and where one part stands in front of another.
//!
//! Every pixel knows how deep it lies, so that a ball can stand behind one half of a body and in front of the other ([`Shot::draw`]).
//!
//! It is fast because a ray only asks the parts whose tile of the picture it goes through.

use bf_core::dmath;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::scene::{SPOT, to_world};

use super::draw::{INK, W2, put};

/// Three numbers, as the rays need them: a place or a way.
pub(super) type F3 = [f32; 3];

/// Where the light comes from (the world: right, up, to the camera).
const LIGHT: F3 = [-0.4505, 0.8209, 0.3504];

fn sub(a: F3, b: F3) -> F3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add(a: F3, b: F3) -> F3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn mul(a: F3, k: f32) -> F3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn dot(a: F3, b: F3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn len(a: F3) -> f32 {
    dot(a, a).sqrt()
}

/// How a part is coloured, dark to light, by the light that falls on it.
#[derive(Clone, Copy, Debug)]
pub(super) enum Paint {
    /// Flat tones.
    Tones(&'static [V3]),
    /// Flat tones, but the last bit of a rod (from this far along on, 0 to 1) is another colour.
    Tipped(&'static [V3], f32, V3),
    /// A box with a stripe along it: where across its middle, and how wide to each side.
    Striped(&'static [V3], &'static [V3], f32, f32),
    /// An eye: where it looks (in its own frame), how big the pupil is (the cosine of its edge), how far the lid hangs down
    /// (-1 open, 1 shut) and the lid's tones.
    Eye(F3, f32, f32, &'static [V3]),
}

/// What a part is, in the frame it belongs to: `x` along its nose, `y` to its left, `z` up.
#[derive(Clone, Copy, Debug)]
pub(super) enum Form {
    /// A blob round `.0`, that far to each side.
    Blob(F3, F3),
    /// A rod from `.0` to `.1`, as thick as this at its ends.
    Rod(F3, F3, f32, f32),
    /// A box round `.0`, that far to each side, its edges rounded.
    Slab(F3, F3, f32),
}

/// One piece of a body.
#[derive(Clone, Copy, Debug)]
pub(super) struct Part {
    pub(super) form: Form,
    pub(super) paint: Paint,
    /// Pieces of one group melt into each other, `soft` far; between groups there is ink.
    pub(super) group: u16,
    pub(super) soft: f32,
    /// Which of the body's frames it is in.
    pub(super) frame: usize,
}

/// A frame in the world: where its middle is, and its ways: along the nose, to the left, up.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    pub(super) o: F3,
    pub(super) m: [F3; 3],
}

impl Place {
    /// On the floor at `q` (ring frame), `z` high, its nose along `th` (ring frame, radians).
    pub(super) fn on(q: W2, z: f64, th: f64) -> Place {
        let o = to_world(q[0], q[1], z);
        let f = to_world(dmath::cos(th), dmath::sin(th), 0.0);
        let f = [f[0] as f32, 0.0, f[2] as f32];
        // (up x nose)
        let l = [f[2], 0.0, -f[0]];
        Place {
            o: o.map(|v| v as f32),
            m: [f, l, [0.0, 1.0, 0.0]],
        }
    }

    /// The point `p` of this frame (times `k`) in the world.
    pub(super) fn at(&self, p: F3, k: f32) -> F3 {
        let v = self.way(p);
        add(self.o, mul(v, k))
    }

    /// The point `w` of the world in this frame, where one of its units is `k`.
    pub(super) fn finds(&self, w: F3, k: f32) -> F3 {
        mul(self.back(sub(w, self.o)), 1.0 / k)
    }

    /// The way `p` of this frame in the world.
    pub(super) fn way(&self, p: F3) -> F3 {
        add(add(mul(self.m[0], p[0]), mul(self.m[1], p[1])), mul(self.m[2], p[2]))
    }

    /// The way `v` of the world in this frame.
    fn back(&self, v: F3) -> F3 {
        [dot(v, self.m[0]), dot(v, self.m[1]), dot(v, self.m[2])]
    }

    /// A frame on this one: its middle at `p` (times `k`), turned to the left by `yaw`, its nose up by `pitch`, rolled over to its
    /// left by `roll`.
    pub(super) fn sub(&self, p: F3, k: f32, yaw: f64, pitch: f64, roll: f64) -> Place {
        let t = |a: F3, b: F3, th: f64| {
            let (c, s) = (dmath::cos(th) as f32, dmath::sin(th) as f32);
            (add(mul(a, c), mul(b, s)), sub(mul(b, c), mul(a, s)))
        };
        let [f, l, u] = self.m;
        let (f, l) = t(f, l, yaw);
        let (f, u) = t(f, u, pitch);
        let (u, l) = t(u, l, roll);
        Place {
            o: self.at(p, k),
            m: [f, l, u],
        }
    }
}

impl Form {
    fn dist(&self, p: F3) -> f32 {
        match *self {
            Form::Blob(c, r) => {
                let q = sub(p, c);
                let a = [q[0] / r[0], q[1] / r[1], q[2] / r[2]];
                let b = [a[0] / r[0], a[1] / r[1], a[2] / r[2]];
                let k = len(a);
                k * (k - 1.0) / len(b).max(1e-6)
            }
            Form::Rod(a, b, ra, rb) => {
                let u = Self::along(p, a, b);
                len(sub(sub(p, a), mul(sub(b, a), u))) - (ra + (rb - ra) * u)
            }
            Form::Slab(c, h, r) => {
                let q: F3 = std::array::from_fn(|i| (p[i] - c[i]).abs() - (h[i] - r));
                let out = len(q.map(|v| v.max(0.0)));
                out + q[0].max(q[1]).max(q[2]).min(0.0) - r
            }
        }
    }

    /// How far along the rod from `a` to `b` a point is, 0 to 1.
    fn along(p: F3, a: F3, b: F3) -> f32 {
        let ab = sub(b, a);
        (dot(sub(p, a), ab) / dot(ab, ab).max(1e-9)).clamp(0.0, 1.0)
    }

    /// The ball round it: its middle and radius.
    fn ball(&self) -> (F3, f32) {
        match *self {
            Form::Blob(c, r) => (c, r[0].max(r[1]).max(r[2])),
            Form::Rod(a, b, ra, rb) => (mul(add(a, b), 0.5), len(sub(b, a)) * 0.5 + ra.max(rb)),
            Form::Slab(c, h, _) => (c, len(h)),
        }
    }
}

impl Paint {
    /// The colour at `p` (in the part's frame) with the surface facing `n` there, `lam` the light on it (-1 to 1).
    fn at(&self, form: &Form, p: F3, n: F3, lam: f32) -> V3 {
        let tone = |t: &[V3]| -> V3 {
            let k = t.len();
            let i = ((lam + 0.35) / 1.3 * k as f32).max(0.0) as usize;
            t[i.min(k - 1)]
        };
        match *self {
            Paint::Tones(t) => tone(t),
            Paint::Tipped(t, from, tip) => match *form {
                Form::Rod(a, b, ..) if Form::along(p, a, b) > from => tip,
                _ => tone(t),
            },
            Paint::Striped(t, s, at, half) => match *form {
                Form::Slab(c, ..) if (p[1] - c[1] - at).abs() < half => tone(s),
                _ => tone(t),
            },
            Paint::Eye(look, pupil, lid, t) => {
                // the lid, lighter than the hide, and a line under it
                if lid > -0.9 && n[2] > -lid {
                    return if n[2] < 0.24 - lid.min(0.5) && lid > 0.3 {
                        INK
                    } else {
                        tone(t)
                    };
                }
                if n[2] > -lid - 0.18 && lid > -0.9 {
                    return INK;
                }
                let k = dot(n, look) / len(look).max(1e-6);
                // the glint sits on the pupil's upper left, wherever it looks
                if k > pupil {
                    INK
                } else if lam < -0.05 {
                    [206.0, 206.0, 222.0]
                } else {
                    [250.0, 250.0, 250.0]
                }
            }
        }
    }
}

/// A body: its frames, its pieces (those of one group next to each other) and how big it is (world units to one of its own).
#[derive(Clone, Debug)]
pub(super) struct Body {
    pub(super) k: f32,
    pub(super) frames: Vec<Place>,
    pub(super) parts: Vec<Part>,
}

/// A pixel of a body.
#[derive(Clone, Copy, Debug)]
struct Px {
    /// How deep it lies (the camera's own depth); past everything when there is nothing.
    z: f32,
    group: u16,
    col: [f32; 3],
}

const NOTHING: Px = Px {
    z: f32::MAX,
    group: u16::MAX,
    col: [0.0; 3],
};

/// A body as the camera sees it.
#[derive(Clone, Debug)]
pub(super) struct Shot {
    x0: i64,
    y0: i64,
    w: i64,
    h: i64,
    px: Vec<Px>,
    /// The ink, inside and round it, with how deep it lies.
    ink: Vec<(i64, i64, f32)>,
    /// The line round that.
    rim: Vec<(i64, i64, f32)>,
}

/// The side of a tile of the picture, in pixels.
const TILE: i64 = 8;
/// How much deeper a pixel has to be than its neighbour for ink between them (units).
const STEP: f32 = 0.24;

/// A part ready for the rays: where the ball round it is on the picture, and from how deep to how deep it lies.
struct Seen {
    c: (f32, f32),
    r: f32,
    near: f32,
    far: f32,
}

impl Body {
    pub(super) fn new(k: f64) -> Body {
        Body {
            k: k as f32,
            frames: Vec::new(),
            parts: Vec::new(),
        }
    }

    /// Adds a frame and says its number.
    pub(super) fn frame(&mut self, p: Place) -> usize {
        self.frames.push(p);
        self.frames.len() - 1
    }

    pub(super) fn add(&mut self, frame: usize, group: u16, soft: f32, paint: Paint, form: Form) {
        self.parts.push(Part {
            form,
            paint,
            group,
            soft,
            frame,
        });
    }

    /// How far the nearest surface is from the point whose place in each frame is `p`, and whose it is.
    fn field(&self, list: &[u16], p: &[F3]) -> (f32, usize) {
        let (mut best, mut who) = (f32::MAX, 0);
        let (mut cur, mut cur_who, mut group) = (f32::MAX, 0, u16::MAX);
        for &i in list {
            let q = &self.parts[i as usize];
            let v = q.form.dist(p[q.frame]);
            if q.group == group {
                let k = q.soft.max(1e-3);
                let h = (0.5 + 0.5 * (cur - v) / k).clamp(0.0, 1.0);
                if v < cur {
                    cur_who = i as usize;
                }
                cur = cur * (1.0 - h) + v * h - k * h * (1.0 - h);
            } else {
                if cur < best {
                    (best, who) = (cur, cur_who);
                }
                (cur, cur_who, group) = (v, i as usize, q.group);
            }
        }
        if cur < best {
            (best, who) = (cur, cur_who);
        }
        (best, who)
    }

    /// Looks at it.
    pub(super) fn shoot(&self, cam: &Cam) -> Option<Shot> {
        let (pos, m) = (cam.pos.map(|v| v as f32), cam.m.map(|r| r.map(|v| v as f32)));
        let (f, cx, cy) = (cam.f as f32, cam.cx as f32, cam.cy as f32);
        let seen: Vec<Seen> = self
            .parts
            .iter()
            .map(|q| {
                let (c, r) = q.form.ball();
                let d = sub(self.frames[q.frame].at(c, self.k), pos);
                let r = (r + q.soft) * self.k;
                let z = dot(d, m[2]).max(0.5);
                Seen {
                    c: (cx + f * dot(d, m[0]) / z, cy - f * dot(d, m[1]) / z),
                    r: r * f / z * 1.03 + 1.0,
                    near: z - r,
                    far: z + r,
                }
            })
            .collect();
        let side = |g: &dyn Fn(&Seen) -> f32, low: bool| -> f32 {
            seen.iter().map(g).fold(if low { f32::MAX } else { f32::MIN }, |a, b| {
                if low { a.min(b) } else { a.max(b) }
            })
        };
        let x0 = (side(&|s| s.c.0 - s.r, true).max(-8.0) as i64 - 3).max(-3);
        let x1 = (side(&|s| s.c.0 + s.r, false).min(W as f32 + 8.0) as i64 + 3).min(W as i64 + 3);
        let y0 = (side(&|s| s.c.1 - s.r, true).max(-8.0) as i64 - 3).max(-3);
        let y1 = (side(&|s| s.c.1 + s.r, false).min(H as f32 + 8.0) as i64 + 3).min(H as i64 + 3);
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        let (w, h) = (x1 - x0, y1 - y0);
        let mut px = vec![NOTHING; (w * h) as usize];
        // (each frame's own idea of where the camera stands)
        let eye: Vec<F3> = self
            .frames
            .iter()
            .map(|q| mul(q.back(sub(pos, q.o)), 1.0 / self.k))
            .collect();
        let mut list: Vec<u16> = Vec::new();
        let mut at: Vec<F3> = vec![[0.0; 3]; self.frames.len()];
        let mut ways = at.clone();
        for ty in 0..=(h - 1) / TILE {
            for tx in 0..=(w - 1) / TILE {
                let (ax, ay) = ((x0 + tx * TILE) as f32, (y0 + ty * TILE) as f32);
                let (bx, by) = (ax + TILE as f32, ay + TILE as f32);
                list.clear();
                let (mut near, mut far) = (f32::MAX, 0.0f32);
                for (i, s) in seen.iter().enumerate() {
                    let (dx, dy) = (s.c.0 - s.c.0.clamp(ax, bx), s.c.1 - s.c.1.clamp(ay, by));
                    if dx * dx + dy * dy <= s.r * s.r {
                        list.push(i as u16);
                        near = near.min(s.near);
                        far = far.max(s.far);
                    }
                }
                if list.is_empty() {
                    continue;
                }
                for y in ty * TILE..((ty + 1) * TILE).min(h) {
                    for x in tx * TILE..((tx + 1) * TILE).min(w) {
                        let d = [((x0 + x) as f32 + 0.5 - cx) / f, -((y0 + y) as f32 + 0.5 - cy) / f, 1.0];
                        let way: F3 = std::array::from_fn(|c| d[0] * m[0][c] + d[1] * m[1][c] + d[2] * m[2][c]);
                        // (lengths along the ray in the body's own units: `long` of them to one unit of depth)
                        let long = len(way) / self.k;
                        let way = mul(way, 1.0 / len(way));
                        for (q, o) in self.frames.iter().zip(&mut ways) {
                            *o = q.back(way);
                        }
                        let (mut t, end) = (near * long, far * long);
                        for _ in 0..56 {
                            for ((a, e), v) in at.iter_mut().zip(&eye).zip(&ways) {
                                *a = add(*e, mul(*v, t));
                            }
                            let (v, who) = self.field(&list, &at);
                            if v < 0.008 {
                                px[(y * w + x) as usize] = self.lit(&list, &at, who, t / long);
                                break;
                            }
                            t += v * 0.92;
                            if t > end {
                                break;
                            }
                        }
                    }
                }
            }
        }
        Some(Shot::inked(x0, y0, w, h, px))
    }

    /// The pixel where a ray has met part `who`.
    fn lit(&self, list: &[u16], at: &[F3], who: usize, z: f32) -> Px {
        const E: f32 = 0.02;
        const TETRA: [F3; 4] = [[1.0, -1.0, -1.0], [-1.0, -1.0, 1.0], [-1.0, 1.0, -1.0], [1.0, 1.0, 1.0]];
        let mut n = [0.0; 3];
        let mut q = at.to_vec();
        for e in TETRA {
            for ((o, a), f) in q.iter_mut().zip(at).zip(&self.frames) {
                *o = add(*a, mul(f.back(e), E));
            }
            n = add(n, mul(e, self.field(list, &q).0));
        }
        let n = mul(n, 1.0 / len(n).max(1e-9));
        let part = &self.parts[who];
        let col = part.paint.at(
            &part.form,
            at[part.frame],
            self.frames[part.frame].back(n),
            dot(n, LIGHT),
        );
        Px {
            z,
            group: part.group,
            col: col.map(|v| v as f32),
        }
    }

    /// What throws its shadow: every piece's outline as the ring's spot sees it, in flat pieces ([`super::act::Act::shadows`]).
    pub(super) fn casts(&self) -> Vec<[V3; 4]> {
        const N: usize = 10;
        let spot = SPOT.map(|v| v as f32);
        let mut out = Vec::new();
        let mut flat = |pts: &[F3]| {
            let v = |i: usize| pts[i.min(pts.len() - 1)].map(f64::from);
            let mut i = 1;
            while i + 1 < pts.len() {
                out.push([v(0), v(i), v(i + 1), v(i + 2)]);
                i += 2;
            }
        };
        for q in &self.parts {
            let f = &self.frames[q.frame];
            // (the ring of points round `c`, `r` to each side, that the light just touches)
            let ring = |c: F3, r: F3| -> Vec<F3> {
                let l = f.back(sub(f.at(c, self.k), spot));
                let l = [l[0] / r[0], l[1] / r[1], l[2] / r[2]];
                let l = mul(l, 1.0 / len(l).max(1e-6));
                let a = if l[0].abs() < 0.7 {
                    [1.0, 0.0, 0.0]
                } else {
                    [0.0, 1.0, 0.0]
                };
                let a = sub(a, mul(l, dot(a, l)));
                let a = mul(a, 1.0 / len(a));
                let b = [
                    l[1] * a[2] - l[2] * a[1],
                    l[2] * a[0] - l[0] * a[2],
                    l[0] * a[1] - l[1] * a[0],
                ];
                (0..N)
                    .map(|i| {
                        let th = i as f64 * dmath::TAU / N as f64;
                        let u = add(mul(a, dmath::cos(th) as f32), mul(b, dmath::sin(th) as f32));
                        let p = f.at(add(c, [u[0] * r[0], u[1] * r[1], u[2] * r[2]]), self.k);
                        // (what is under the floor throws none)
                        [p[0], p[1].max(0.0), p[2]]
                    })
                    .collect()
            };
            match q.form {
                Form::Blob(c, r) => flat(&ring(c, r)),
                Form::Rod(a, b, ra, rb) => {
                    let (p, q) = (ring(a, [ra; 3]), ring(b, [rb; 3]));
                    flat(&p);
                    flat(&q);
                    // the two sides of it that are farthest apart
                    let n = N / 2;
                    for i in 0..n {
                        flat(&[p[i], p[i + n], q[i + n], q[i]]);
                    }
                }
                Form::Slab(c, h, _) => {
                    let v = |x: f32, y: f32, z: f32| {
                        let p = f.at([c[0] + x * h[0], c[1] + y * h[1], c[2] + z * h[2]], self.k);
                        [p[0], p[1].max(0.0), p[2]]
                    };
                    let s = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
                    flat(&s.map(|(a, b)| v(a, b, 1.0)));
                    flat(&s.map(|(a, b)| v(a, 0.0, b)));
                    flat(&s.map(|(a, b)| v(0.0, a, b)));
                }
            }
        }
        out
    }
}

impl Shot {
    /// Puts the ink on: between groups, where one thing stands in front of another, and round everything.
    fn inked(x0: i64, y0: i64, w: i64, h: i64, px: Vec<Px>) -> Shot {
        let at = |x: i64, y: i64| -> Px {
            if x < 0 || y < 0 || x >= w || y >= h {
                NOTHING
            } else {
                px[(y * w + x) as usize]
            }
        };
        let there = |q: &Px| q.z < 1e6;
        const NEXT: [(i64, i64); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
        let mut ink = Vec::new();
        let mut round = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let q = at(x, y);
                if there(&q) {
                    // (the line lies on whatever is behind)
                    let line = NEXT.iter().any(|d| {
                        let o = at(x + d.0, y + d.1);
                        there(&o)
                            && (q.z > o.z + STEP
                                || q.group != o.group && (q.z, q.group) > (o.z + 0.004, o.group)
                                || q.group > o.group && (q.z - o.z).abs() <= 0.004)
                    });
                    if line {
                        ink.push((x0 + x, y0 + y, q.z));
                    }
                } else if let Some(z) = NEXT
                    .iter()
                    .map(|d| at(x + d.0, y + d.1).z)
                    .filter(|z| *z < 1e6)
                    .reduce(f32::min)
                {
                    round.push((x, y, z));
                }
            }
        }
        let mut lined = vec![false; (w * h) as usize];
        for &(x, y, _) in &round {
            lined[(y * w + x) as usize] = true;
        }
        let mut rim = Vec::new();
        for &(x, y, z) in &round {
            for d in NEXT {
                let (a, b) = (x + d.0, y + d.1);
                if a >= 0 && b >= 0 && a < w && b < h && !lined[(b * w + a) as usize] && !there(&at(a, b)) {
                    lined[(b * w + a) as usize] = true;
                    rim.push((x0 + a, y0 + b, z));
                }
            }
        }
        ink.extend(round.into_iter().map(|(x, y, z)| (x0 + x, y0 + y, z)));
        Shot {
            x0,
            y0,
            w,
            h,
            px,
            ink,
            rim,
        }
    }

    /// How deep the pixel (of the picture) lies, if the body is there.
    pub(super) fn depth(&self, x: i64, y: i64) -> Option<f32> {
        let (x, y) = (x - self.x0, y - self.y0);
        (x >= 0 && y >= 0 && x < self.w && y < self.h)
            .then(|| self.px[(y * self.w + x) as usize].z)
            .filter(|z| *z < 1e6)
    }

    /// Whether any of its pixels is as deep as `which` says.
    pub(super) fn has(&self, which: impl Fn(f32) -> bool) -> bool {
        self.px.iter().any(|q| q.z < 1e6 && which(q.z))
    }

    /// Draws those of its pixels that `which` lets through (where they are, and how deep), with a line of `edge` round the ink where
    /// that is some (a dark thing on a dark floor).
    pub(super) fn draw(&self, arr: &mut Img<f32>, edge: Option<(V3, f64)>, which: impl Fn(i64, i64, f32) -> bool) {
        if let Some((col, a)) = edge {
            for &(x, y, z) in &self.rim {
                if which(x, y, z) {
                    put(arr, x, y, col, a);
                }
            }
        }
        for (i, q) in self.px.iter().enumerate() {
            if q.z < 1e6 {
                let (x, y) = (self.x0 + i as i64 % self.w, self.y0 + i as i64 / self.w);
                if which(x, y, q.z) {
                    put(arr, x, y, q.col.map(f64::from), 1.0);
                }
            }
        }
        for &(x, y, z) in &self.ink {
            if which(x, y, z) {
                put(arr, x, y, INK, 1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ball_is_round_lit_from_the_left_and_has_one_line_round_it() {
        const TONES: [V3; 3] = [[10.0, 0.0, 0.0], [20.0, 0.0, 0.0], [30.0, 0.0, 0.0]];
        let cam = Cam::new([0.12, 0.25, 0.0], 27.5, 0.0, 58.0, 36.0, Some(288.0), 0.0, 0.1);
        let mut b = Body::new(1.0);
        let f = b.frame(Place::on([0.0; 2], 0.6, 0.0));
        b.add(f, 1, 0.0, Paint::Tones(&TONES), Form::Rod([0.0; 3], [0.0; 3], 0.6, 0.6));
        let s = b.shoot(&cam).unwrap();
        let (cx, cy) = cam.wp(&[[0.0, 0.6, 0.0]])[0];
        let on = |x: i64, y: i64| s.depth(x, y).is_some();
        let (cx, cy) = (cx.round() as i64, cy.round() as i64);
        let r = (0..60).take_while(|&i| on(cx + i, cy)).count() as i64;
        assert!((14..=26).contains(&r), "{r}");
        assert!(on(cx, cy - r + 2) && on(cx, cy + r - 2) && !on(cx + r, cy + r));
        let mut arr = Img::filled(360, 640, &[200.0f32; 3]);
        s.draw(&mut arr, None, |_, _, _| true);
        let red = |x: i64, y: i64| arr.px(x as usize, y as usize)[0];
        assert!(red(cx - r / 2, cy - r / 2) > red(cx + r / 2, cy + r / 2));
        let ink = INK[0] as f32;
        assert!((red(cx + r, cy) - ink).abs() < 1.0 && (red(cx + r + 2, cy) - 200.0).abs() < 1.0);
        // nothing of it where nobody lets it through
        assert!(!s.has(|_| false) && s.has(|z| z < 100.0));
    }
}
