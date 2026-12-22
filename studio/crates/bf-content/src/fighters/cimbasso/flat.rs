//! The one tool that draws the CIMBASSO's scenery: a painted board ([`Board`]) standing, leaning, falling or lying
//! anywhere in the ring, with thickness and with holes, seen by the ring's own camera.
//!
//! A board's paint is an [`Art`], a small picture measured in ring units. For every pixel the board covers, the ray
//! through that pixel is met with the board's near face and, where the face is open (a window, the edge), with the
//! slices behind it, so a hole shows the board's thickness and what is really behind it. What stands in front of a pixel
//! hides it: the balls as spheres, everything else by the frame's depth. A ball's shadow falls on the board from the
//! ring's spot, as it does on the canvas.

use bf_core::dmath;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::pil;
use bf_picture::raster::Frame;
use bf_picture::scene::{R_BALL as R, SPOT, to_world};

/// A point of the ring frame, or of a board (across it, up it).
pub(super) type P2 = [f64; 2];

/// The ink every piece of scenery is outlined in, and the raw wood of its edges.
pub(super) const INK: V3 = [24.0, 14.0, 20.0];
pub(super) const WOOD: V3 = [196.0, 146.0, 92.0];

/// Pixels of an [`Art`] per ring unit.
const PPU: f64 = 40.0;
/// The alpha of a pixel that is its own light (a lit window): the shade does not dim it.
const LIT: u8 = 254;

/// A picture on a board, in ring units: `a` across it, `v` up it. Its alpha is 0 where the board is open, 255 where
/// it is solid, [`LIT`] where it is solid and shines, less where one sees through it.
#[derive(Clone, Debug)]
pub(super) struct Art {
    img: Img<u8>,
    a0: f64,
    v1: f64,
}

impl Art {
    /// An empty board from `(a0, v0)` to `(a1, v1)`.
    pub(super) fn new(a0: f64, v0: f64, a1: f64, v1: f64) -> Art {
        Art {
            img: Img::new(
                ((a1 - a0) * PPU).ceil() as usize + 1,
                ((v1 - v0) * PPU).ceil() as usize + 1,
                4,
            ),
            a0,
            v1,
        }
    }

    /// The board's extent: `(a0, v0, a1, v1)`.
    pub(super) fn extent(&self) -> (f64, f64, f64, f64) {
        (
            self.a0,
            self.v1 - self.img.h as f64 / PPU,
            self.a0 + self.img.w as f64 / PPU,
            self.v1,
        )
    }

    fn to_px(&self, q: P2) -> (f64, f64) {
        ((q[0] - self.a0) * PPU, (self.v1 - q[1]) * PPU)
    }

    /// The pixel at `(a, v)`, or a hole outside the board.
    pub(super) fn at(&self, a: f64, v: f64) -> [u8; 4] {
        let (x, y) = ((a - self.a0) * PPU, (self.v1 - v) * PPU);
        if !(x >= 0.0 && y >= 0.0 && x < self.img.w as f64 && y < self.img.h as f64) {
            return [0; 4];
        }
        let i = self.img.at(x as usize, y as usize);
        std::array::from_fn(|c| self.img.data[i + c])
    }

    /// The pixel at `(a, v)` where the board is solid.
    fn solid_at(&self, a: f64, v: f64) -> Option<[u8; 4]> {
        Some(self.at(a, v)).filter(|px| px[3] >= LIT)
    }

    fn fill(&mut self, pts: &[P2], px: [u8; 4]) {
        let q: Vec<(f64, f64)> = pts.iter().map(|&p| self.to_px(p)).collect();
        pil::polygon(&mut self.img, &q, &px);
    }

    /// A solid polygon.
    pub(super) fn poly(&mut self, pts: &[P2], col: V3) {
        self.fill(pts, ink(col, 255));
    }

    /// A polygon that shines.
    pub(super) fn lit(&mut self, pts: &[P2], col: V3) {
        self.fill(pts, ink(col, LIT));
    }

    /// A polygon one sees through, `a` (0 to 1) solid.
    pub(super) fn sheer(&mut self, pts: &[P2], col: V3, a: f64) {
        self.fill(pts, ink(col, (a * 250.0) as u8));
    }

    /// A polygon cut out of the board.
    pub(super) fn cut(&mut self, pts: &[P2]) {
        self.fill(pts, [0; 4]);
    }

    pub(super) fn rect(&mut self, a0: f64, v0: f64, a1: f64, v1: f64, col: V3) {
        self.poly(&quad(a0, v0, a1, v1), col);
    }

    pub(super) fn disc(&mut self, c: P2, r: f64, col: V3) {
        self.poly(&round(c, r, r, 18), col);
    }

    /// A line `w` wide.
    pub(super) fn bar(&mut self, p: P2, q: P2, w: f64, col: V3) {
        let d = [q[0] - p[0], q[1] - p[1]];
        let l = dmath::hypot(d[0], d[1]).max(1e-9);
        let n = [-d[1] / l * w / 2.0, d[0] / l * w / 2.0];
        self.poly(
            &[
                [p[0] + n[0], p[1] + n[1]],
                [q[0] + n[0], q[1] + n[1]],
                [q[0] - n[0], q[1] - n[1]],
                [p[0] - n[0], p[1] - n[1]],
            ],
            col,
        );
    }

    /// A closed line round a polygon.
    pub(super) fn edge(&mut self, pts: &[P2], w: f64, col: V3) {
        for i in 0..pts.len() {
            self.bar(pts[i], pts[(i + 1) % pts.len()], w, col);
        }
    }

    /// Words in the picture's pixel letters, the middle of their line at `c`, `h` high.
    pub(super) fn words(&mut self, text: &str, c: P2, h: f64, col: V3) {
        let dot = h / 7.0;
        let wide = (text.chars().count() as f64 * 6.0 - 1.0) * dot;
        for (i, ch) in text.chars().enumerate() {
            let Some(g) = bf_picture::font::glyph(ch) else {
                continue;
            };
            for (y, row) in g.iter().enumerate() {
                for (x, on) in row.iter().enumerate() {
                    if *on {
                        let a = c[0] - wide / 2.0 + (i as f64 * 6.0 + x as f64) * dot;
                        let v = c[1] + h / 2.0 - y as f64 * dot;
                        self.rect(a, v - dot, a + dot, v, col);
                    }
                }
            }
        }
    }

    /// Runs `f` over every solid pixel: `(a, v, colour)` to a new colour.
    pub(super) fn tint(&mut self, f: impl Fn(f64, f64, V3) -> V3) {
        let (w, c) = (self.img.w, self.img.c);
        for i in 0..self.img.data.len() / c {
            let px = &mut self.img.data[i * c..i * c + 4];
            if px[3] < LIT {
                continue;
            }
            let a = self.a0 + ((i % w) as f64 + 0.5) / PPU;
            let v = self.v1 - ((i / w) as f64 + 0.5) / PPU;
            let col = f(a, v, [f64::from(px[0]), f64::from(px[1]), f64::from(px[2])]);
            for (p, x) in px.iter_mut().zip(col) {
                *p = x.clamp(0.0, 255.0) as u8;
            }
        }
    }

    /// Keeps of this picture only what is solid in `of`.
    pub(super) fn within(&mut self, of: &Art) {
        let w = self.img.w;
        for i in 0..self.img.data.len() / 4 {
            let a = self.a0 + ((i % w) as f64 + 0.5) / PPU;
            let v = self.v1 - ((i / w) as f64 + 0.5) / PPU;
            if of.at(a, v)[3] == 0 {
                self.img.data[i * 4 + 3] = 0;
            }
        }
    }
}

fn ink(col: V3, a: u8) -> [u8; 4] {
    let q = |x: f64| x.clamp(0.0, 255.0) as u8;
    [q(col[0]), q(col[1]), q(col[2]), a]
}

/// A rectangle's corners.
pub(super) fn quad(a0: f64, v0: f64, a1: f64, v1: f64) -> [P2; 4] {
    [[a0, v0], [a1, v0], [a1, v1], [a0, v1]]
}

/// `n` points round an oval.
pub(super) fn round(c: P2, ra: f64, rv: f64, n: usize) -> Vec<P2> {
    (0..n)
        .map(|i| {
            let th = dmath::TAU * i as f64 / n as f64;
            [c[0] + ra * dmath::cos(th), c[1] + rv * dmath::sin(th)]
        })
        .collect()
}

pub(super) fn scale(c: V3, k: f64) -> V3 {
    c.map(|x| (x * k).clamp(0.0, 255.0))
}

pub(super) fn mix(a: V3, b: V3, k: f64) -> V3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}

fn add(a: V3, b: V3, k: f64) -> V3 {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// To the right on the screen, along the floor (ring frame), for a board that falls along `u`.
pub(super) fn across(u: P2) -> P2 {
    let e = [-u[1], u[0]];
    if e[0] - e[1] < 0.0 { [-e[0], -e[1]] } else { e }
}

/// A board in the ring: a point of its foot, its two directions, and the way its thickness goes (all in the world).
#[derive(Clone, Copy, Debug)]
pub(super) struct Board {
    pub(super) o: V3,
    pub(super) a: V3,
    pub(super) v: V3,
    pub(super) n: V3,
    pub(super) th: f64,
}

/// A ring direction in the world.
fn way(d: P2) -> V3 {
    to_world(d[0], d[1], 0.0)
}

impl Board {
    /// A front standing on its foot at `base`, falling along `u`: `tilt` in degrees, 0 upright, 90 flat on the floor along
    /// `u`, below 0 leaning back. Its thickness is on the side that ends up on top (`n`).
    pub(super) fn falling(base: P2, y: f64, u: P2, tilt: f64, th: f64) -> Board {
        let r = tilt.to_radians();
        let (s, c) = (dmath::sin(r), dmath::cos(r));
        let (uw, ew) = (way(u), way(across(u)));
        let up = [0.0, 1.0, 0.0];
        // (lying the other way, along -u, the side on top is the other one)
        let n = add(scale3(up, s), uw, -c);
        let b = Board {
            o: to_world(base[0], base[1], y),
            a: ew,
            v: add(scale3(up, c), uw, s),
            n,
            th,
        };
        if tilt < 0.0 { b.flip() } else { b }
    }

    /// The same board with its thickness on its other side.
    fn flip(self) -> Board {
        Board {
            n: scale3(self.n, -1.0),
            ..self
        }
    }

    /// A door's leaf or a shutter: hinged on the upright line through the board point `(a, 0)` of `of`, turned `deg` degrees out of
    /// its plane toward its `n` side; its own `a` runs away from the hinge along `side` (1 or -1) of the parent's.
    pub(super) fn leaf(of: &Board, a: f64, v: f64, side: f64, deg: f64, th: f64) -> Board {
        let r = deg.to_radians();
        let (s, c) = (dmath::sin(r), dmath::cos(r));
        let o = add(add(add(of.o, of.a, a), of.v, v), of.n, of.th);
        let ax = add(scale3(of.a, side * c), of.n, s);
        let n = add(scale3(of.a, -side * s), of.n, c);
        Board { o, a: ax, v: of.v, n, th }
    }

    /// The world point at `(a, v)` of the board, `k` out along its thickness.
    pub(super) fn at(&self, a: f64, v: f64, k: f64) -> V3 {
        add(add(add(self.o, self.a, a), self.v, v), self.n, k)
    }
}

fn scale3(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

/// How a board is painted.
pub(super) struct Paint<'a> {
    /// What is on its `n` side, and on the other.
    pub(super) top: &'a Art,
    pub(super) under: &'a Art,
    /// Its edges.
    pub(super) edge: V3,
    /// How bright it is.
    pub(super) shade: f64,
    /// What else is cut out of it, at `(a, v)`.
    pub(super) gone: Option<&'a dyn Fn(f64, f64) -> bool>,
    /// The floor cuts it: nothing of it below the floor shows.
    pub(super) floor: bool,
    /// Whether the balls and everything drawn so far hide what is behind them (false: it is drawn under them all).
    pub(super) hidden: bool,
    /// Light added to it.
    pub(super) glow: V3,
    /// How far before it something must be to hide it (the ropes are thin, and near).
    pub(super) slack: f64,
    /// A bump under its cloth: for `(a, v)`, where on the picture to look instead and how bright.
    pub(super) bump: Option<&'a dyn Fn(f64, f64) -> (f64, f64, f64)>,
}

impl<'a> Paint<'a> {
    pub(super) fn new(top: &'a Art, under: &'a Art) -> Paint<'a> {
        Paint {
            top,
            under,
            edge: WOOD,
            shade: 1.0,
            gone: None,
            floor: false,
            hidden: true,
            glow: [0.0; 3],
            slack: 0.35,
            bump: None,
        }
    }
}

/// Where the balls are, for what hides behind them and for their shadows: the world, and in front of the camera.
struct Balls {
    at: Vec<(V3, V3, f64)>,
}

impl Balls {
    fn of(f: &FrameCtx<'_>) -> Balls {
        let at = f
            .fs
            .iter()
            .filter(|s| s.vis && s.scale > 0.05)
            .map(|s| {
                let c = to_world(s.p[0], s.p[1], R + s.lift);
                (c, cam1(f.cam, c), R * s.scale)
            })
            .collect();
        Balls { at }
    }

    /// Whether a ball stands before the point `z` along the ray `r` (its z is 1).
    fn before(&self, r: V3, z: f64) -> bool {
        self.at.iter().any(|&(_, c, rad)| {
            let rad = rad * 1.06;
            let rr = dot(r, r);
            let b = dot(r, c) / rr;
            let gap = dot(c, c) - b * b * rr;
            gap < rad * rad && b - ((rad * rad - gap) / rr).sqrt() < z
        })
    }

    /// Whether a ball keeps the spot's light from the world point `p`.
    fn shades(&self, p: V3) -> bool {
        let d = sub(SPOT, p);
        let l2 = dot(d, d);
        self.at.iter().any(|&(c, _, rad)| {
            let q = sub(c, p);
            let s = dot(q, d) / l2;
            if !(0.0..1.0).contains(&s) {
                return false;
            }
            let g = sub(q, scale3(d, s));
            dot(g, g) < rad * rad
        })
    }
}

fn cam1(cam: &Cam, p: V3) -> V3 {
    let d = sub(p, cam.pos);
    [dot(d, cam.m[0]), dot(d, cam.m[1]), dot(d, cam.m[2])]
}

fn cam_dir(cam: &Cam, d: V3) -> V3 {
    [dot(d, cam.m[0]), dot(d, cam.m[1]), dot(d, cam.m[2])]
}

/// Draws a board into the frame, inked round its outline and its holes.
pub(super) fn draw(fr: &mut Frame, f: &FrameCtx<'_>, b: &Board, p: &Paint<'_>) {
    const SLICES: usize = 6;
    let cam = f.cam;
    let (a0, v0, a1, v1) = p.top.extent();
    let mut lo = (f64::MAX, f64::MAX);
    let mut hi = (f64::MIN, f64::MIN);
    for (a, v) in [(a0, v0), (a1, v0), (a1, v1), (a0, v1)] {
        for k in [0.0, b.th] {
            let c = cam1(cam, b.at(a, v, k));
            if c[2] < 1.0 {
                return;
            }
            let s = (cam.cx + cam.f * c[0] / c[2], cam.cy - cam.f * c[1] / c[2]);
            lo = (lo.0.min(s.0), lo.1.min(s.1));
            hi = (hi.0.max(s.0), hi.1.max(s.1));
        }
    }
    let (x0, y0) = ((lo.0 - 2.0).max(0.0) as usize, (lo.1 - 2.0).max(0.0) as usize);
    if hi.0 < 0.0 || hi.1 < 0.0 || x0 >= W || y0 >= H {
        return;
    }
    let (x1, y1) = (((hi.0 + 2.0) as usize).min(W - 1), ((hi.1 + 2.0) as usize).min(H - 1));
    let (wide, high) = (x1 - x0 + 1, y1 - y0 + 1);
    let (oc, ac, vc, nc) = (cam1(cam, b.o), cam_dir(cam, b.a), cam_dir(cam, b.v), cam_dir(cam, b.n));
    // which of its sides faces the camera
    let faces = -dot(oc, nc) > b.th / 2.0;
    let face = if faces { p.top } else { p.under };
    let balls = Balls::of(f);
    // 0 nothing, 1 the face, 2 an edge, 3 hidden
    let mut label = vec![0u8; wide * high];
    let mut depth = vec![0f32; wide * high];
    let mut col = vec![[0f32; 4]; wide * high];
    for y in 0..high {
        for x in 0..wide {
            let r = [
                ((x0 + x) as f64 + 0.5 - cam.cx) / cam.f,
                -((y0 + y) as f64 + 0.5 - cam.cy) / cam.f,
                1.0,
            ];
            let rn = dot(r, nc);
            if rn.abs() < 1e-9 {
                continue;
            }
            // (the depth, across, up) where the ray meets the slice `k` out
            let meet = |k: f64| {
                let z = (dot(oc, nc) + k) / rn;
                let q = sub(scale3(r, z), oc);
                (z, dot(q, ac), dot(q, vc))
            };
            let solid = |art: &Art, a: f64, v: f64| {
                let px = art.at(a, v);
                if px[3] == 0 || p.gone.is_some_and(|g| g(a, v)) {
                    None
                } else {
                    Some(px)
                }
            };
            let under_floor = |a: f64, v: f64, k: f64| p.floor && b.at(a, v, k)[1] < 0.0;
            let i = y * wide + x;
            let near = if faces { b.th } else { 0.0 };
            let (z, a, v) = meet(near);
            let mut hit = None;
            let (la, lv, bright) = p.bump.map_or((a, v, 1.0), |b| b(a, v));
            if z > 0.0
                && !under_floor(a, v, near)
                && let Some(px) = solid(face, a, v)
            {
                let px = face.solid_at(la, lv).unwrap_or(px);
                let base = [f64::from(px[0]), f64::from(px[1]), f64::from(px[2])];
                let at = b.at(a, v, near);
                let dim = if px[3] == LIT {
                    1.0
                } else if balls.shades(at) {
                    0.52 * p.shade
                } else {
                    p.shade
                };
                let c = add(scale(base, dim * bright), p.glow, 1.0);
                let alpha = if px[3] >= LIT { 1.0 } else { f64::from(px[3]) / 250.0 };
                hit = Some((1u8, z, c, alpha));
            } else if b.th > 0.0 {
                for j in 1..=SLICES {
                    let off = b.th * j as f64 / SLICES as f64;
                    let k = if faces { b.th - off } else { off };
                    let (z, a, v) = meet(k);
                    if z > 0.0
                        && !under_floor(a, v, k)
                        && let Some(px) = solid(face, a, v)
                        && px[3] >= LIT
                    {
                        hit = Some((2, z, add(scale(p.edge, 0.72 * p.shade), p.glow, 1.0), 1.0));
                        break;
                    }
                }
            }
            let Some((what, z, c, alpha)) = hit else {
                continue;
            };
            let there = f64::from(fr.dep.data[(y0 + y) * W + x0 + x]);
            if p.hidden && (balls.before(r, z) || there < z - p.slack) {
                label[i] = 3;
                continue;
            }
            label[i] = what;
            depth[i] = z as f32;
            col[i] = [c[0] as f32, c[1] as f32, c[2] as f32, alpha as f32];
        }
    }
    // the ink: round the outline, round the holes, and where the face meets its edge
    for y in 0..high {
        for x in 0..wide {
            let i = y * wide + x;
            let me = label[i];
            if me == 0 || me == 3 {
                continue;
            }
            let near = |dx: i64, dy: i64| {
                let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                if nx < 0 || ny < 0 || nx >= wide as i64 || ny >= high as i64 {
                    0
                } else {
                    label[ny as usize * wide + nx as usize]
                }
            };
            let round = [near(-1, 0), near(1, 0), near(0, -1), near(0, 1)];
            let inked = round.contains(&0) || (me == 2 && round.contains(&1));
            let c = col[i];
            let a = if inked && c[3] > 0.99 { 1.0 } else { c[3] };
            let c = if inked && c[3] > 0.99 {
                INK.map(|v| v as f32)
            } else {
                [c[0], c[1], c[2]]
            };
            let at = (y0 + y) * W + x0 + x;
            for (ch, &v) in c.iter().enumerate() {
                let old = f32::from(fr.pil.data[at * 3 + ch]);
                fr.pil.data[at * 3 + ch] = (old + (v - old) * a).clamp(0.0, 255.0) as u8;
            }
            if a > 0.5 {
                fr.dep.data[at] = depth[i];
            }
        }
    }
}
