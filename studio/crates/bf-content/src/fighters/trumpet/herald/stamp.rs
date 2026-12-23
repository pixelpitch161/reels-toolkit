//! A flat drawing in a few strokes, each stroke with its ink line round it: the feather, the gloves, the medals, the little
//! king. It is drawn into a small window of its own and then laid on the picture at one depth, so that a ball that stands in
//! front of it covers it.

use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::raster::Frame;

use super::kit::{self, P2};
use super::tints::INK;

/// A drawing in a window round a place on the picture.
#[derive(Clone, Debug)]
pub(super) struct Stamp {
    x0: i64,
    y0: i64,
    n: usize,
    /// What is done (a colour, or nothing), and the stroke that is being drawn.
    done: Vec<Option<[u8; 3]>>,
    now: Vec<Option<[u8; 3]>>,
}

fn bytes(c: V3) -> [u8; 3] {
    c.map(|v| v.clamp(0.0, 255.0) as u8)
}

impl Stamp {
    /// An empty one, `half` pixels to every side of `c`.
    pub(super) fn new(c: P2, half: f64) -> Stamp {
        let half = half.clamp(4.0, 400.0).ceil() as i64;
        let n = (2 * half) as usize;
        let ok = c.0.is_finite() && c.1.is_finite();
        let c = if ok { c } else { (-1e4, -1e4) };
        Stamp {
            x0: c.0.round() as i64 - half,
            y0: c.1.round() as i64 - half,
            n,
            done: vec![None; n * n],
            now: vec![None; n * n],
        }
    }

    fn cell(&self, x: i64, y: i64) -> Option<usize> {
        let (u, v) = (x - self.x0, y - self.y0);
        (u >= 0 && v >= 0 && u < self.n as i64 && v < self.n as i64).then(|| v as usize * self.n + u as usize)
    }

    fn put(&mut self, x: i64, y: i64, col: [u8; 3]) {
        if let Some(i) = self.cell(x, y) {
            self.now[i] = Some(col);
        }
    }

    pub(super) fn dot(&mut self, x: f64, y: f64, col: V3) {
        self.put(x.floor() as i64, y.floor() as i64, bytes(col));
    }

    pub(super) fn oval(&mut self, c: P2, rx: f64, ry: f64, col: V3) {
        let col = bytes(col);
        kit::round(c, rx, ry, |x, y, _| self.put(x, y, col));
    }

    pub(super) fn line(&mut self, a: P2, b: P2, w: f64, col: V3) {
        let col = bytes(col);
        kit::along(a, b, w, |x, y, _, _| self.put(x, y, col));
    }

    pub(super) fn fill(&mut self, pts: &[P2], col: V3) {
        let col = bytes(col);
        kit::spans(pts, |x, y| self.put(x, y, col));
    }

    /// Only where this stroke already has something: a shade, a pattern.
    pub(super) fn tint(&mut self, pts: &[P2], col: V3) {
        let col = bytes(col);
        let mut on = Vec::new();
        kit::spans(pts, |x, y| on.push((x, y)));
        for (x, y) in on {
            if let Some(i) = self.cell(x, y)
                && self.now[i].is_some()
            {
                self.now[i] = Some(col);
            }
        }
    }

    /// The stroke is done; it goes over what is there, with a line of ink round it.
    pub(super) fn ink(&mut self) {
        let n = self.n as i64;
        let line = bytes(INK);
        for v in 0..n {
            for u in 0..n {
                let i = (v * n + u) as usize;
                if self.now[i].is_some() {
                    continue;
                }
                let near = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(a, b)| {
                    let (p, q) = (u + a, v + b);
                    p >= 0 && q >= 0 && p < n && q < n && self.now[(q * n + p) as usize].is_some()
                });
                if near {
                    self.done[i] = Some(line);
                }
            }
        }
        self.bare();
    }

    /// The stroke is done; it goes over what is there as it is.
    pub(super) fn bare(&mut self) {
        for (d, q) in self.done.iter_mut().zip(&mut self.now) {
            if let Some(c) = q.take() {
                *d = Some(c);
            }
        }
    }

    /// Every pixel of it that is on the picture.
    fn pixels(&self) -> impl Iterator<Item = (usize, [u8; 3])> + '_ {
        self.done.iter().enumerate().filter_map(|(i, c)| {
            let c = (*c)?;
            let (x, y) = (self.x0 + (i % self.n) as i64, self.y0 + (i / self.n) as i64);
            (x >= 0 && y >= 0 && x < W as i64 && y < H as i64).then(|| (y as usize * W + x as usize, c))
        })
    }

    /// Lays it on the picture, `z` deep.
    pub(super) fn lay(&self, fr: &mut Frame, z: f64) {
        let z = z as f32;
        for (i, c) in self.pixels() {
            if z <= fr.dep.data[i] + 0.02 {
                fr.pil.data[3 * i..3 * i + 3].copy_from_slice(&c);
                fr.dep.data[i] = z;
            }
        }
    }

    /// Straight on a picture, `a` of it.
    pub(super) fn on(&self, arr: &mut Img<f32>, a: f64) {
        for (i, c) in self.pixels() {
            for (d, v) in arr.data[3 * i..3 * i + 3].iter_mut().zip(c) {
                *d = (f64::from(*d) * (1.0 - a) + f64::from(v) * a) as f32;
            }
        }
    }

    /// The same on a picture with its own see-through channel, however big that is.
    pub(super) fn onto(&self, out: &mut Img<u8>) {
        for (i, c) in self.done.iter().enumerate() {
            let Some(c) = c else { continue };
            let (x, y) = (self.x0 + (i % self.n) as i64, self.y0 + (i / self.n) as i64);
            if x >= 0 && y >= 0 && x < out.w as i64 && y < out.h as i64 {
                let at = (y as usize * out.w + x as usize) * 4;
                out.data[at..at + 3].copy_from_slice(c);
                out.data[at + 3] = 255;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stroke_has_its_ink_round_it_and_hides_behind_what_is_nearer() {
        let mut s = Stamp::new((100.0, 100.0), 20.0);
        s.oval((100.0, 100.0), 6.0, 6.0, [200.0, 10.0, 10.0]);
        s.ink();
        s.fill(
            &[(98.0, 98.0), (102.0, 98.0), (102.0, 102.0), (98.0, 102.0)],
            [10.0, 200.0, 10.0],
        );
        s.bare();
        let mut fr = Frame::new([0.0, 0.0, 255.0]);
        fr.dep.data.fill(9.0);
        fr.dep.data[100 * W + 100] = 2.0;
        s.lay(&mut fr, 5.0);
        let at = |x: usize, y: usize| <[u8; 3]>::try_from(&fr.pil.data[3 * (y * W + x)..3 * (y * W + x) + 3]).unwrap();
        assert_eq!(at(99, 99), [10, 200, 10]);
        assert_eq!(at(95, 100), [200, 10, 10]);
        assert_eq!(at(93, 100), bytes(INK));
        assert_eq!(at(100, 100), [0, 0, 255], "it is behind what is nearer");
        assert_eq!(at(80, 100), [0, 0, 255]);
    }
}
