//! What the goose's scenes share: things drawn already and laid among the balls ([`Prop`]), where a point of the ring is
//! on the screen, and the fight's events of this form.

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::camera::Cam;
use bf_picture::config::W;
use bf_picture::img::Img;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, to_world};

use super::flock::feather;
use super::ink::{P2, dice, flat, smooth};
use crate::fighters::sarrusophone::canvas::{Canvas, Rgb};
use crate::fighters::sarrusophone::track::U;

/// A point of the ring's floor, in ring units.
pub(super) type W2 = [f64; 2];

/// Something drawn already, to be laid among the balls: at depth `z`, `a` of it.
pub(super) struct Prop {
    pub cv: Canvas,
    pub z: f64,
    pub a: f64,
}

impl Prop {
    /// Solid.
    pub fn new(cv: Canvas, z: f64) -> Prop {
        Prop { cv, z, a: 1.0 }
    }

    /// Its pixels (`y * W + x`) that nothing nearer covers in the finished picture's `depth`.
    pub fn shown(&self, depth: &Img<f32>) -> Vec<usize> {
        let mut at = self.cv.covers();
        at.retain(|&i| depth.px(i % W, i / W)[0] >= self.z as f32 - 1e-3);
        at
    }

    /// Lays it on the frame.
    pub fn lay(&self, fr: &mut Frame) {
        if self.a >= 1.0 {
            self.cv.lay(fr, self.z);
        } else if self.a > 0.0 {
            self.cv.lay_glass(fr, self.z, self.a);
        }
    }
}

/// Where a point of the ring is on the screen, `h` world units over the floor, in pixels.
pub(super) fn screen(cam: &Cam, q: W2, h: f64) -> P2 {
    cam.wp(&[to_world(q[0], q[1], h)])[0]
}

/// How far that point is from the camera.
pub(super) fn depth(cam: &Cam, q: W2, h: f64) -> f64 {
    cam.depth(&[to_world(q[0], q[1], h)])[0]
}

/// The scale of the drawings there: 1 where a ball's radius is 27 px.
pub(super) fn scale(cam: &Cam, q: W2, h: f64) -> f64 {
    R * cam.f / depth(cam, q, h) / 27.0
}

/// The fight's events of `kind` that fighter `k`'s goose made.
pub(super) fn mine<'a>(p: &'a PictureCtx, k: usize, kind: &'a str) -> impl Iterator<Item = &'a Event> {
    p.rec
        .events
        .iter()
        .filter(move |e| e.kind == kind && e.who() == Some(k))
}

/// Samples a second of a [`Path`].
pub(super) const HZ: f64 = 60.0;

/// Where a ball is all through the fight, looked up instead of worked out.
#[derive(Clone, Debug, Default)]
pub(super) struct Path {
    /// Where it is, and how high off the floor.
    at: Vec<(W2, f64)>,
    /// How far it has come by then.
    pub gone: Vec<f64>,
}

impl Path {
    /// Of fighter `k`.
    pub fn new(p: &PictureCtx, k: usize) -> Path {
        let n = (p.show.grid.dur * HZ).ceil() as usize + 2;
        let at = (0..n).map(|i| {
            let b = p.fighter(k, i as f64 / HZ);
            (b.p, b.lift)
        });
        Path::of(at.collect())
    }

    /// Of these places, [`HZ`] a second.
    pub fn of(at: Vec<(W2, f64)>) -> Path {
        let mut far = 0.0;
        let gone = (0..at.len())
            .map(|i| {
                if i > 0 {
                    far += gap(at[i - 1].0, at[i].0);
                }
                far
            })
            .collect();
        Path { at, gone }
    }

    /// Where it is at `t`, and how high.
    pub fn at(&self, t: f64) -> (W2, f64) {
        let Some(last) = self.at.len().checked_sub(1) else {
            return ([0.0; 2], 0.0);
        };
        let x = (t * HZ).clamp(0.0, last as f64);
        let i = x as usize;
        let (a, b, u) = (self.at[i], self.at[(i + 1).min(last)], x - i as f64);
        (mid(a.0, b.0, u), a.1 + (b.1 - a.1) * u)
    }

    /// The place `far` back along the way it has come by `t`.
    pub fn behind(&self, t: f64, far: f64) -> W2 {
        let last = self.at.len().saturating_sub(1);
        let x = (t * HZ).clamp(0.0, last as f64);
        let i = x as usize;
        let j = (i + 1).min(last);
        let here = self.gone[i] + (self.gone[j] - self.gone[i]) * (x - i as f64);
        let want = here - far;
        if want <= 0.0 {
            return self.at[0].0;
        }
        let n = self.gone[..=j].partition_point(|&g| g < want).clamp(1, last.max(1));
        let (a, b) = (self.gone[n - 1], self.gone[n]);
        mid(self.at[n - 1].0, self.at[n].0, (want - a) / (b - a).max(1e-9))
    }
}

/// `u` of the way from `a` to `b`.
pub(super) fn mid(a: W2, b: W2, u: f64) -> W2 {
    [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
}

/// How far apart two places are.
pub(super) fn gap(a: W2, b: W2) -> f64 {
    let d = [a[0] - b[0], a[1] - b[1]];
    (d[0] * d[0] + d[1] * d[1]).sqrt()
}

/// `a` plus `k` times `b`.
pub(super) fn plus(a: W2, b: W2, k: f64) -> W2 {
    [a[0] + b[0] * k, a[1] + b[1] * k]
}

/// The clock of what goes on in the ring: the K.O. stands still until its caption.
pub(super) fn clock(p: &PictureCtx, t: f64) -> f64 {
    if t > p.t_ko && t < p.t_hs { p.t_ko } else { t }
}

/// Feathers knocked loose at a moment: thrown up from `at`, `h` over the floor, as far as `wide` ring units, then
/// rocking down to the floor.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fluff {
    pub t: f64,
    pub at: W2,
    pub h: f64,
    pub n: u64,
    pub wide: f64,
    pub seed: u64,
}

/// How long they fall (seconds).
pub(super) const FLUFF: f64 = 1.5;

impl Fluff {
    /// Those in the air at `t`.
    pub fn items(&self, cam: &Cam, t: f64, out: &mut Vec<Prop>) {
        let a = t - self.t;
        if !(0.0..FLUFF).contains(&a) {
            return;
        }
        for i in 0..self.n {
            let r = |n: u64| dice(self.seed, 13 * i + n);
            let go = (1.0 - dmath::exp(-a * 6.0)) * (0.35 + 0.65 * r(0)) * self.wide;
            let w = dmath::TAU * r(1);
            let wave = a * (5.0 + 2.0 * r(2)) + 6.0 * r(3);
            let sway = 0.14 * dmath::sin(wave);
            let at = [
                self.at[0] + go * dmath::cos(w) + U[0] * sway,
                self.at[1] + go * dmath::sin(w) + U[1] * sway,
            ];
            let up = self.h + (1.0 - dmath::exp(-a * 7.0)) * (0.3 + 0.9 * r(4)) * self.wide.min(1.6);
            let h = (up - (0.8 + 0.5 * r(5)) * (a - 0.1).max(0.0)).max(0.02);
            let c = screen(cam, at, h);
            let mut cv = Canvas::round(c, 16, 16);
            let rot = dmath::PI * (r(6) - 0.5) + 1.1 * dmath::cos(wave);
            feather(&mut cv, c, rot, 0.85 * scale(cam, at, h), [255, 253, 246]);
            out.push(Prop {
                cv,
                z: depth(cam, at, h),
                a: 1.0 - smooth(FLUFF - 0.35, FLUFF, a),
            });
        }
    }
}

/// A round patch of the floor as a screen polygon.
pub(super) fn patch(cam: &Cam, c: W2, r: f64) -> Vec<P2> {
    (0..14)
        .map(|i| {
            let a = dmath::TAU * f64::from(i) / 14.0;
            screen(cam, [c[0] + r * dmath::cos(a), c[1] + r * dmath::sin(a)], 0.0)
        })
        .collect()
}

/// A shadow of radius `r` (ring units) on the floor `arr`. A black floor swallows it: there it is a little light of the
/// colour `glow` instead.
pub(super) fn shade(p: &PictureCtx, cam: &Cam, c: W2, r: f64, a: f64, glow: Rgb, arr: &mut Img<f32>) {
    let at = screen(cam, c, 0.0);
    let m = (r * 60.0) as i32 + 6;
    let mut cv = Canvas::round(at, m, m);
    let dark = p.dark_floor();
    if dark > 0.3 {
        flat(&mut cv, &patch(cam, c, r * 1.25), glow, None);
        cv.lay_over(arr, 0.6 * a * dark);
    } else {
        flat(&mut cv, &patch(cam, c, r), [14, 8, 24], None);
        cv.lay_over(arr, a);
    }
}

/// A puff of dust `u` (0 to 1) through its life, `r` px wide at its widest.
pub(super) fn dust(cam: &Cam, q: W2, h: f64, u: f64, r: f64) -> Prop {
    let c = screen(cam, q, h + 0.35 * u);
    let mut cv = Canvas::round(c, r as i32 + 4, r as i32 + 4);
    cv.disc(c, r * (0.45 + 0.55 * u.sqrt()), [226, 220, 232]);
    Prop {
        cv,
        z: depth(cam, q, 0.0),
        a: 0.6 * (1.0 - u),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The place behind on a path is that far back along it, round corners too.
    #[test]
    fn behind_is_along_the_path() {
        let at = (0..120).map(|i| {
            let x = f64::from(i) * 0.05;
            ((if x < 3.0 { [x, 0.0] } else { [3.0, x - 3.0] }), 0.0)
        });
        let p = Path::of(at.collect());
        let t = 80.0 / HZ;
        assert!(gap(p.at(t).0, [3.0, 1.0]) < 1e-9);
        assert!(gap(p.behind(t, 0.4), [3.0, 0.6]) < 1e-9);
        assert!(gap(p.behind(t, 2.0), [2.0, 0.0]) < 1e-9);
        assert_eq!(p.behind(t, 50.0), [0.0; 2]);
    }
}
