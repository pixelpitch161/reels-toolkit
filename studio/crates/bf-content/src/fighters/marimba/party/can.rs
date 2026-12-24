//! A piece of paper to draw a prop on: one letter a pixel, in the letters of `sprites.txt`, laid on the picture at the end
//! with a dark line round it. Everything that is drawn by a rule (cones, the mallet, the bandana, the big star, the
//! crescent) is drawn on one, in the picture's own coordinates.
//!
//! The light comes from the upper left. A pixel of a part is light if its upper left neighbour is outside the part, dark if
//! its lower right one is; where a part lies over another there is a dark line between them.

use bf_core::dmath;
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::raster::Frame;

use super::kit::{P2, put};
use super::sprites::{EDGE, Inks, inks};

/// What one can draw on: the ring's picture, in whichever of its forms.
pub(super) trait Paper {
    /// One pixel towards `col`.
    fn put(&mut self, x: i64, y: i64, col: V3, a: f64);
}

impl Paper for Img<f32> {
    fn put(&mut self, x: i64, y: i64, col: V3, a: f64) {
        put(self, x, y, col, a);
    }
}

impl Paper for Img<u8> {
    fn put(&mut self, x: i64, y: i64, col: V3, a: f64) {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return;
        }
        let i = (y as usize * self.w + x as usize) * self.c;
        for (d, &c) in self.data[i..i + 3].iter_mut().zip(&col) {
            // (a cast stops at 0 and 255 by itself)
            *d = (f64::from(*d) * (1.0 - a) + c * a + 0.5) as u8;
        }
    }
}

/// The painter's frame, for something that lies `z` deep.
pub(super) struct On<'a> {
    pub(super) fr: &'a mut Frame,
    pub(super) z: f64,
}

impl Paper for On<'_> {
    fn put(&mut self, x: i64, y: i64, col: V3, a: f64) {
        self.fr.pil.put(x, y, col, a);
        if a > 0.5 && self.z.abs() < 1e5 && x >= 0 && y >= 0 && x < W as i64 && y < H as i64 {
            self.fr.dep.data[y as usize * W + x as usize] = self.z as f32;
        }
    }
}

/// Not a picture but a list: the pixels of what lies `z` deep that nothing nearer covers.
pub(super) struct Seen<'a> {
    pub(super) depth: &'a Img<f32>,
    pub(super) z: f64,
    pub(super) out: Vec<usize>,
}

impl Paper for Seen<'_> {
    fn put(&mut self, x: i64, y: i64, _: V3, a: f64) {
        if a > 0.5 && x >= 0 && y >= 0 && x < W as i64 && y < H as i64 {
            let i = y as usize * W + x as usize;
            if f64::from(self.depth.data[i]) > self.z - 0.01 {
                self.out.push(i);
            }
        }
    }
}

/// Which pixels of a paper: its rows one after the other.
pub(super) type Mask = Vec<bool>;

/// The light and the dark tone of a colour.
pub(super) fn tones(c: u8) -> (u8, u8) {
    let t: &[u8; 2] = match c {
        b'r' => b"qR",
        b't' => b"uT",
        b'p' => b"fP",
        b'y' => b"lY",
        b'b' => b"vB",
        b'o' => b"jO",
        b'g' => b"iG",
        b'w' => b"wd",
        b's' => b"eS",
        b'c' => b"cC",
        b'n' => b"kN",
        b'a' => b"xA",
        b'1' => b"12",
        b'3' => b"34",
        b'5' => b"56",
        b'W' => b"WC",
        b'h' => b"Hh",
        b'd' => b"wD",
        b'x' => b"Wa",
        b'A' => b"aA",
        b'm' => b"mM",
        b'D' => b"dK",
        _ => return (c, c),
    };
    (t[0], t[1])
}

/// How a part is shaded.
#[derive(Clone, Copy)]
pub(super) struct Shade {
    /// A dark line round it where it lies over something.
    pub(super) ink: bool,
    /// A light edge, and how many pixels wide the dark one is.
    pub(super) light: bool,
    pub(super) dark: i64,
    /// The dark tone, if it is not the colour's own.
    pub(super) tone: Option<u8>,
}

/// As most parts are.
pub(super) const PLAIN: Shade = Shade {
    ink: true,
    light: true,
    dark: 1,
    tone: None,
};

/// The paper.
#[derive(Clone, Debug)]
pub(super) struct Can {
    /// The picture's column and row of its first pixel.
    x0: i64,
    y0: i64,
    w: usize,
    h: usize,
    a: Vec<u8>,
}

impl Can {
    /// An empty one round `c`, reaching `rx` and `ry` pixels to each side. (What does not lie anywhere gives an empty one.)
    pub(super) fn round(c: P2, rx: f64, ry: f64) -> Can {
        Can::over(&[(c.0 - rx, c.1 - ry), (c.0 + rx, c.1 + ry)], 0.0)
    }

    /// An empty one that reaches `m` pixels beyond every one of `pts`. It is never much bigger than the picture: what is far
    /// outside is not drawn anyway.
    pub(super) fn over(pts: &[P2], m: f64) -> Can {
        let low = |f: &dyn Fn(&P2) -> f64| pts.iter().map(f).fold(f64::MAX, f64::min) - m;
        let high = |f: &dyn Fn(&P2) -> f64| pts.iter().map(f).fold(f64::MIN, f64::max) + m;
        let (xa, xb) = (low(&|p| p.0), high(&|p| p.0));
        let (ya, yb) = (low(&|p| p.1), high(&|p| p.1));
        if pts.iter().any(|p| !p.0.is_finite() || !p.1.is_finite()) || xb < xa || yb < ya {
            return Can {
                x0: 0,
                y0: 0,
                w: 0,
                h: 0,
                a: Vec::new(),
            };
        }
        const OUT: f64 = 60.0;
        let hold = |a: f64, b: f64, most: usize| {
            let a = a.floor().clamp(-OUT, most as f64 + OUT) as i64;
            (a, b.ceil().clamp(a as f64, most as f64 + OUT) as i64)
        };
        let (x0, x1) = hold(xa, xb, W);
        let (y0, y1) = hold(ya, yb, H);
        let (w, h) = ((x1 - x0 + 1) as usize, (y1 - y0 + 1) as usize);
        Can {
            x0,
            y0,
            w,
            h,
            a: vec![b'.'; w * h],
        }
    }

    /// Where the pixels lie: column, row, and the pixel's place in the paper.
    pub(super) fn spots(&self) -> impl Iterator<Item = (f64, f64, usize)> + use<> {
        let (x0, y0, w, h) = (self.x0, self.y0, self.w, self.h);
        (0..w * h).map(move |i| {
            (
                (x0 + (i % w.max(1)) as i64) as f64,
                (y0 + (i / w.max(1)) as i64) as f64,
                i,
            )
        })
    }

    // ------------------------------------------------------------ masks

    /// Every pixel `on` says yes to.
    pub(super) fn mask(&self, on: impl Fn(f64, f64) -> bool) -> Mask {
        self.spots().map(|(x, y, _)| on(x, y)).collect()
    }

    /// An oval. (Big ones are a little fuller, or they get a single pixel at each end.)
    pub(super) fn ell(&self, c: P2, rx: f64, ry: f64) -> Mask {
        let full = |r: f64| if r > 6.0 { r + 0.4 } else { r.max(0.1) };
        let (rx, ry) = (full(rx), full(ry));
        self.mask(|x, y| {
            let (dx, dy) = ((x - c.0) / rx, (y - c.1) / ry);
            dx * dx + dy * dy <= 1.0
        })
    }

    #[allow(dead_code)] // for the turns to come
    pub(super) fn rect(&self, a: P2, b: P2) -> Mask {
        self.mask(|x, y| x >= a.0 && x <= b.0 && y >= a.1 && y <= b.1)
    }

    pub(super) fn poly(&self, p: &[P2]) -> Mask {
        self.mask(|x, y| {
            let mut on = false;
            for (i, &(x0, y0)) in p.iter().enumerate() {
                let (x1, y1) = p[(i + 1) % p.len()];
                if (y0 > y) != (y1 > y) && x < (x1 - x0) * (y - y0) / (y1 - y0) + x0 + 1e-6 {
                    on = !on;
                }
            }
            on
        })
    }

    /// A thick line with round ends, `w` wide.
    pub(super) fn cap(&self, a: P2, b: P2, w: f64) -> Mask {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = (dx * dx + dy * dy).max(1e-9);
        self.mask(|x, y| {
            let t = (((x - a.0) * dx + (y - a.1) * dy) / l).clamp(0.0, 1.0);
            let (ex, ey) = (x - a.0 - t * dx, y - a.1 - t * dy);
            ex * ex + ey * ey <= w * w / 4.0
        })
    }

    /// The mask moved by whole pixels.
    pub(super) fn shift(&self, m: &Mask, dx: i64, dy: i64) -> Mask {
        let (w, h) = (self.w as i64, self.h as i64);
        (0..w * h)
            .map(|i| {
                let (x, y) = (i % w - dx, i / w - dy);
                x >= 0 && y >= 0 && x < w && y < h && m[(y * w + x) as usize]
            })
            .collect()
    }

    /// The mask and every pixel next to it.
    pub(super) fn grow(&self, m: &Mask) -> Mask {
        let (w, h) = (self.w, self.h);
        let mut out = m.clone();
        for i in 0..w * h {
            if m[i] {
                let (x, y) = (i % w, i / w);
                if x > 0 {
                    out[i - 1] = true;
                }
                if x + 1 < w {
                    out[i + 1] = true;
                }
                if y > 0 {
                    out[i - w] = true;
                }
                if y + 1 < h {
                    out[i + w] = true;
                }
            }
        }
        out
    }

    // ------------------------------------------------------------ paint

    /// The letter at place `i`.
    pub(super) fn at(&self, i: usize) -> u8 {
        self.a[i]
    }

    pub(super) fn set(&mut self, i: usize, c: u8) {
        self.a[i] = c;
    }

    /// The place of the picture's pixel (`x`, `y`), if it is on the paper.
    pub(super) fn place(&self, x: i64, y: i64) -> Option<usize> {
        let (i, j) = (x - self.x0, y - self.y0);
        (i >= 0 && j >= 0 && i < self.w as i64 && j < self.h as i64).then(|| j as usize * self.w + i as usize)
    }

    pub(super) fn dot(&mut self, c: u8, x: i64, y: i64) {
        if let Some(i) = self.place(x, y) {
            self.a[i] = c;
        }
    }

    pub(super) fn fill(&mut self, m: &Mask, c: u8) {
        for (a, &on) in self.a.iter_mut().zip(m) {
            if on {
                *a = c;
            }
        }
    }

    /// A dark line round `m` wherever something lies beside it.
    pub(super) fn over_ink(&mut self, m: &Mask) {
        let g = self.grow(m);
        for (i, a) in self.a.iter_mut().enumerate() {
            if g[i] && !m[i] && *a != b'.' {
                *a = b'K';
            }
        }
    }

    /// Paints a part: its colour, its light and its dark edge.
    pub(super) fn part(&mut self, m: &Mask, c: u8, o: Shade) {
        let (l, d) = tones(c);
        let d = o.tone.unwrap_or(d);
        if o.ink {
            self.over_ink(m);
        }
        self.fill(m, c);
        if o.light {
            let s = self.shift(m, 1, 1);
            for i in 0..m.len() {
                if m[i] && !s[i] {
                    self.a[i] = l;
                }
            }
        }
        for k in 1..=o.dark {
            let s = self.shift(m, -k, -k);
            for i in 0..m.len() {
                if m[i] && !s[i] {
                    self.a[i] = d;
                }
            }
        }
    }

    /// The dark line round everything.
    pub(super) fn outline(&mut self) {
        let m: Mask = self.a.iter().map(|&c| c != b'.').collect();
        let g = self.grow(&m);
        for (i, a) in self.a.iter_mut().enumerate() {
            if g[i] && !m[i] {
                *a = b'K';
            }
        }
    }

    /// Lays it on the picture.
    pub(super) fn lay(&self, arr: &mut dyn Paper) {
        self.lay_in(arr, inks(), false);
    }

    /// The same in other colours, or with a light line round it (it lies straight on the floor).
    pub(super) fn lay_in(&self, arr: &mut dyn Paper, inks: &Inks, edge: bool) {
        if edge {
            let m: Mask = self.a.iter().map(|&c| c != b'.').collect();
            let g = self.grow(&m);
            for (x, y, i) in self.spots() {
                if g[i] && !m[i] {
                    arr.put(x as i64, y as i64, EDGE, 0.7);
                }
            }
        }
        for (x, y, i) in self.spots() {
            if self.a[i] != b'.' {
                arr.put(x as i64, y as i64, inks[usize::from(self.a[i]) & 127], 1.0);
            }
        }
    }
}

/// A saw's tooth: 1 at every whole number, 0 between them.
pub(super) fn tri(v: f64) -> f64 {
    (v.rem_euclid(1.0) - 0.5).abs() * 2.0
}

/// `p` and a step of `r` pixels along `a`.
pub(super) fn step(p: P2, a: f64, r: f64) -> P2 {
    (p.0 + r * dmath::cos(a), p.1 + r * dmath::sin(a))
}
