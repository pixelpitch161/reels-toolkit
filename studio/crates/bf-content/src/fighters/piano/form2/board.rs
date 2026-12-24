//! What the second form's PIANO is drawn on: the harp seal's canvas of hard pixels, with a way to turn and to scale all that
//! is drawn on it as it is drawn (never the finished pixels, that frays), and a few more shapes. And its colours.

use bf_core::dmath;
use bf_picture::camera::Cam;
use bf_picture::img::Img;
use bf_picture::scene;

pub(super) use super::canvas::{Canvas, P2, Rgb, near};

pub(super) type W2 = [f64; 2];

pub(super) const INK: Rgb = [16, 14, 26];
/// Black lacquer: dark, body, its shine, its bright shine; the light on its edges.
pub(super) const LAC: [Rgb; 4] = [[24, 26, 44], [48, 56, 98], [104, 150, 236], [196, 224, 255]];
pub(super) const RIM: Rgb = [120, 170, 255];
/// Ivory: the top, a groove, the front edge.
pub(super) const IV: [Rgb; 3] = [[248, 249, 255], [206, 214, 236], [140, 154, 192]];
/// Ebony and its light.
pub(super) const EB: [Rgb; 2] = [[26, 26, 42], [70, 78, 116]];
pub(super) const BRASS: [Rgb; 3] = [[238, 180, 60], [255, 232, 150], [150, 94, 28]];
pub(super) const FELT: [Rgb; 2] = [[214, 40, 62], [140, 18, 40]];
/// Its own blue: body, light, dark.
pub(super) const BLUE: [Rgb; 3] = [[84, 156, 255], [176, 214, 255], [34, 78, 176]];
/// The red key's alone.
pub(super) const RED: [Rgb; 3] = [[232, 40, 48], [255, 138, 124], [142, 16, 32]];
pub(super) const WHITE: Rgb = [255, 255, 255];
pub(super) const GOLD: [Rgb; 3] = [[222, 160, 52], [255, 218, 110], [146, 88, 30]];

pub(super) fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

pub(super) fn lerp2(a: P2, b: P2, u: f64) -> P2 {
    (lerp(a.0, b.0, u), lerp(a.1, b.1, u))
}

pub(super) fn morph(a: &[P2], b: &[P2], u: f64) -> Vec<P2> {
    a.iter().zip(b).map(|(p, q)| lerp2(*p, *q, u)).collect()
}

/// `p` turned round `c` by `deg` degrees (clockwise on the picture).
pub(super) fn turn(p: P2, deg: f64, c: P2) -> P2 {
    let (s, k) = (dmath::sin(deg.to_radians()), dmath::cos(deg.to_radians()));
    let (x, y) = (p.0 - c.0, p.1 - c.1);
    (c.0 + x * k - y * s, c.1 + x * s + y * k)
}

pub(super) fn turned(p: &[P2], deg: f64, c: P2) -> Vec<P2> {
    p.iter().map(|q| turn(*q, deg, c)).collect()
}

/// `p`, `k` times as large, moved to `c`.
pub(super) fn placed(p: &[P2], c: P2, k: f64) -> Vec<P2> {
    p.iter().map(|q| (c.0 + q.0 * k, c.1 + q.1 * k)).collect()
}

/// 0 before `a`, 1 after `b`, and smooth between.
pub(super) fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// A bump: 0 at `a` and `b` and 1 halfway.
pub(super) fn hill(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    4.0 * u * (1.0 - u)
}

/// Where the ring point `q`, `h` high, is on the picture.
pub(super) fn px(cam: &Cam, q: W2, h: f64) -> P2 {
    let s = cam.wp(&[scene::to_world(q[0], q[1], h)])[0];
    (s.0, s.1)
}

/// How far from the camera that is.
pub(super) fn deep(cam: &Cam, q: W2, h: f64) -> f64 {
    cam.depth(&[scene::to_world(q[0], q[1], h)])[0]
}

/// A canvas and how what is drawn on it is turned and scaled: the point (0, 0) of a drawing lies at `o` on the picture.
#[derive(Clone, Debug)]
pub(super) struct Board {
    pub(super) cv: Canvas,
    o: P2,
    deg: f64,
    k: f64,
}

impl Board {
    /// An empty one, (0, 0) at `o`, that holds `rx` pixels to either side and `ry` up and down.
    pub(super) fn new(o: P2, rx: i32, ry: i32) -> Board {
        let o = (o.0.round(), o.1.round());
        Board {
            cv: Canvas::round(o, rx, ry),
            o,
            deg: 0.0,
            k: 1.0,
        }
    }

    /// An empty one for a drawing in the picture's own pixels round the points `p`.
    pub(super) fn over(p: &[P2], m: f64) -> Board {
        let (mut a, mut b) = (p[0], p[0]);
        for q in p {
            a = (a.0.min(q.0), a.1.min(q.1));
            b = (b.0.max(q.0), b.1.max(q.1));
        }
        // (nothing beyond the picture is of use)
        let lim = |v: f64| v.clamp(-80.0, 760.0) as i32;
        let (x0, y0) = (lim((a.0 - m).floor()), lim((a.1 - m).floor()));
        let (x1, y1) = (lim((b.0 + m).ceil()), lim((b.1 + m).ceil()));
        Board {
            cv: Canvas::new(x0, y0, x1 - x0 + 1, y1 - y0 + 1),
            o: (0.0, 0.0),
            deg: 0.0,
            k: 1.0,
        }
    }

    /// An empty one for a drawing in the picture's own pixels, anywhere on it.
    pub(super) fn all_over() -> Board {
        Board::over(&[(0.0, 0.0), (359.0, 639.0)], 0.0)
    }

    pub(super) fn tilt(mut self, deg: f64) -> Board {
        self.deg = deg;
        self
    }

    pub(super) fn zoom(mut self, k: f64) -> Board {
        self.k = k;
        self
    }

    /// An empty one with the same window and the same way to draw.
    pub(super) fn sub(&self) -> Board {
        Board {
            cv: Canvas::new(self.cv.x0, self.cv.y0, self.cv.w, self.cv.h),
            ..*self
        }
    }

    /// An empty one with the same way to draw, whose window is only `rx` by `ry` round the point `c` of the drawing.
    pub(super) fn part(&self, c: P2, rx: f64, ry: f64) -> Board {
        let c = self.at(c);
        let r = |v: f64| (v * self.k.max(1.0)).ceil() as i32;
        Board {
            cv: Canvas::round(c, r(rx), r(ry)),
            ..*self
        }
    }

    /// Where the drawing's point `p` is on the picture.
    pub(super) fn at(&self, p: P2) -> P2 {
        let p = if self.deg == 0.0 {
            p
        } else {
            turn(p, self.deg, (0.0, 0.0))
        };
        (self.o.0 + p.0 * self.k, self.o.1 + p.1 * self.k)
    }

    fn all(&self, p: &[P2]) -> Vec<P2> {
        p.iter().map(|q| self.at(*q)).collect()
    }

    pub(super) fn poly(&mut self, p: &[P2], col: Rgb) {
        self.poly_by(p, col, 0.35);
    }

    /// A polygon grown by `m` pixels.
    pub(super) fn poly_by(&mut self, p: &[P2], col: Rgb, m: f64) {
        let p = self.all(p);
        self.cv.fill(&p, 1.0, |x, y| near(&p, x, y, m).then_some(col));
    }

    pub(super) fn ellipse(&mut self, c: P2, rx: f64, ry: f64, col: Rgb) {
        let c = self.at(c);
        self.cv.ellipse(c, rx * self.k, ry * self.k, col);
    }

    pub(super) fn disc(&mut self, c: P2, r: f64, col: Rgb) {
        self.ellipse(c, r, r, col);
    }

    pub(super) fn rod(&mut self, a: P2, b: P2, ra: f64, rb: f64, col: Rgb) {
        let (a, b) = (self.at(a), self.at(b));
        self.cv.rod(a, b, ra * self.k, rb * self.k, col);
    }

    pub(super) fn line(&mut self, a: P2, b: P2, w: f64, col: Rgb) {
        self.rod(a, b, 0.5 * w, 0.5 * w, col);
    }

    pub(super) fn path(&mut self, p: &[P2], w: f64, col: Rgb) {
        for s in p.windows(2) {
            self.line(s[0], s[1], w, col);
        }
    }

    /// A polygon with a light edge to the upper left and a dark one to the lower right, `w` pixels wide. The light stays where
    /// it is however the thing is turned: that is what makes it look solid while it tumbles. `cols`: body, light, dark.
    pub(super) fn bevel(&mut self, p: &[P2], cols: [Rgb; 3], w: f64) {
        let (p, w) = (self.all(p), w * self.k);
        self.cv.fill(&p, 1.0, |x, y| {
            if !near(&p, x, y, 0.35) {
                None
            } else if !near(&p, x + w, y + w, 0.35) {
                Some(cols[2])
            } else if !near(&p, x - w, y - w, 0.35) {
                Some(cols[1])
            } else {
                Some(cols[0])
            }
        });
    }

    /// A picture in letters (`.`: nothing), its bottom middle at `at`; its top row is `lean` pixels to the side.
    pub(super) fn letters(&mut self, rows: &[&str], at: P2, pal: impl Fn(u8) -> Rgb, lean: f64, flip: bool) {
        let at = self.at(at);
        let n = rows.len();
        for (j, r) in rows.iter().enumerate() {
            let off = lean * (n - 1 - j) as f64 / (n.max(2) - 1) as f64;
            let w = r.len();
            for (i, ch) in r.bytes().enumerate() {
                if ch != b'.' {
                    let i = if flip { w - 1 - i } else { i };
                    let x = (at.0 - w as f64 / 2.0 + i as f64 + off + 0.01).floor();
                    let y = (at.1 - n as f64 + j as f64 + 0.01).floor();
                    self.cv.put(x as i32, y as i32, pal(ch));
                }
            }
        }
    }

    /// Throws away what is not `ok` (x, y: the middles of the picture's pixels).
    pub(super) fn keep(&mut self, ok: impl Fn(f64, f64) -> bool) {
        let mut cv = Canvas::new(self.cv.x0, self.cv.y0, self.cv.w, self.cv.h);
        self.cv.each(|x, y, c| {
            if ok(f64::from(x) + 0.5, f64::from(y) + 0.5) {
                cv.put(x, y, c);
            }
        });
        self.cv = cv;
    }

    /// One pixel of light along its upper left edge.
    pub(super) fn rim(&mut self, col: Rgb) {
        let was = self.cv.clone();
        was.each(|x, y, _| {
            if was.get(x - 1, y - 1).is_none() {
                self.cv.put(x, y, col);
            }
        });
    }

    /// It the other way round, turned about its own middle.
    pub(super) fn mirrored(&self) -> Board {
        let mut out = self.sub();
        let mid = (2.0 * self.o.0) as i32 - 1;
        self.cv.each(|x, y, c| out.cv.put(mid - x, y, c));
        out
    }

    pub(super) fn outline(&mut self, col: Rgb) {
        self.cv.outline(col);
    }

    pub(super) fn outline2(&mut self, col: Rgb) {
        self.cv.outline(col);
        self.cv.outline(col);
    }

    pub(super) fn stamp(&mut self, o: &Board) {
        self.cv.stamp(&o.cv);
    }

    /// Lays over this one only what `mask` also has.
    pub(super) fn stamp_in(&mut self, o: &Board, mask: &Board) {
        let cv = &mut self.cv;
        o.cv.each(|x, y, c| {
            if mask.cv.get(x, y).is_some() {
                cv.put(x, y, c);
            }
        });
    }

    pub(super) fn lay(&self, arr: &mut Img<f32>) {
        self.cv.lay(arr, 1.0);
    }

    pub(super) fn lay_thin(&self, arr: &mut Img<f32>, a: f64) {
        self.cv.lay(arr, a);
    }
}

/// A star of `n` points round `c`, from `r1` out to `r0` pixels.
pub(super) fn star(c: P2, r0: f64, r1: f64, n: usize, th: f64) -> Vec<P2> {
    (0..2 * n)
        .map(|i| {
            let a = dmath::PI * i as f64 / n as f64 + th - dmath::PI / 2.0;
            let r = if i % 2 == 0 { r0 } else { r1 };
            (c.0 + r * dmath::cos(a), c.1 + r * dmath::sin(a))
        })
        .collect()
}

/// A comic burst: ink, white, yellow.
pub(super) fn bang(arr: &mut Img<f32>, c: P2, r: f64, n: usize) {
    let mut b = Board::over(&[(c.0 - r, c.1 - r), (c.0 + r, c.1 + r)], 3.0);
    b.poly(&star(c, r, r * 0.52, n, 0.2), WHITE);
    b.outline(INK);
    b.poly(&star(c, r * 0.72, r * 0.42, n, 0.2), [255, 214, 84]);
    b.lay(arr);
}

/// A shadow on the floor under the ring point `q`: `rx` by `ry` pixels.
pub(super) fn shadow(arr: &mut Img<f32>, cam: &Cam, q: W2, rx: f64, ry: f64, a: f64) {
    let c = px(cam, q, 0.0);
    let mut b = Board::over(&[(c.0 - rx, c.1 - ry), (c.0 + rx, c.1 + ry)], 2.0);
    b.ellipse(c, rx, ry, [14, 8, 34]);
    b.lay_thin(arr, a);
}
