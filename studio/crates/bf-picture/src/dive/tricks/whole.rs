//! What is done to the picture as a whole: on the finished world, but under the bars, the numbers, the texts and the top bar.
//!
//! Grey but for somebody ([`Fx::grey`], [`Fx::keep`]), the lights standing still ([`Fx::lights_stand`]), a while played again
//! or backwards ([`Fx::play_again`]) with the marks of a tape on it ([`Fx::tape`]), rows torn off and slipped ([`Tear`]), snow
//! ([`Fx::snow`]), its colours apart ([`Fx::apart`]), a fighter that comes at whoever watches ([`Viewer`]) and cracks in the
//! glass before the picture ([`Crack`]).

use bf_core::dmath;

use super::super::air::P3;
use super::super::fx::{Fx, WHITE, lerp, seg};
use super::super::geo::Geo;
use super::super::hud::cut_out;
use super::super::pen::{INK, mix};
use super::{Pictures, Tricks};
use crate::bold::px::{self, Surface, rnd};
use crate::boxlook::{BallOn, View};
use crate::camera::V3;
use crate::img::{Img, Rgb8};

/// A row of squares torn off the picture with whoever stands on it, and slipped to one side: what goes out at one edge of the
/// stage comes in at the other. The balls stay where they are meanwhile: once `by` is as many squares as they have moved,
/// the tear goes and they stand there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tear {
    /// Which row of squares.
    pub row: f64,
    /// How far it has slipped to the right, squares.
    pub by: f64,
}

/// A fighter that flies at whoever watches, or is flat on the glass before the picture. (Its own ball is hidden with
/// [`Body::HIDDEN`](super::super::moves::Body::HIDDEN) meanwhile.)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewer {
    pub who: usize,
    /// Where in the world it comes from, and goes back to: its ball's middle there.
    pub from: P3,
    /// Where on the picture it ends, from 0 to 1 across and down.
    pub to: (f64, f64),
    /// Its radius there, in the picture's widths: at 0.25 it is half as wide as the picture.
    pub r: f64,
    /// How far on its way it is, 0 to 1. It gets big as a thing does that comes at one: late and fast.
    pub u: f64,
    /// Turned on the screen, clockwise, degrees, and its instrument about its upright.
    pub roll: f64,
    pub turn: f64,
    /// How flat it is on the glass, 0 to 1: wider, with a white edge where it touches.
    pub flat: f64,
    /// Its width and its height against the usual.
    pub squash: (f64, f64),
}

impl Viewer {
    /// Fighter `who` from `from`, `u` of the way to the middle of the picture, where it is half as wide as the picture.
    pub fn new(who: usize, from: P3, u: f64) -> Viewer {
        Viewer {
            who,
            from,
            to: (0.5, 0.5),
            r: 0.25,
            u,
            roll: 0.0,
            turn: 0.0,
            flat: 0.0,
            squash: (1.0, 1.0),
        }
    }

    /// Where its ball is on the screen and its radius, pixels.
    fn at(&self, view: &View, size: (usize, usize)) -> Option<((f64, f64), f64)> {
        let s = view.to_screen(self.from.0, self.from.1, self.from.2);
        let r0 = Geo::BALL_R * view.px_per_unit(self.from.0, self.from.1, self.from.2);
        let end = (self.to.0 * size.0 as f64, self.to.1 * size.1 as f64);
        let r1 = self.r * size.0 as f64;
        if !(s.0.is_finite() && s.1.is_finite() && r0 > 0.0 && r1 > 0.0) {
            return None;
        }
        // (at an even speed toward the camera, one over its size goes down evenly)
        let r = 1.0 / lerp(1.0 / r0, 1.0 / r1, self.u);
        let w = if (r1 - r0).abs() < 1e-6 {
            self.u
        } else {
            (r - r0) / (r1 - r0)
        };
        Some(((lerp(s.0, end.0, w), lerp(s.1, end.1, w)), r))
    }

    /// The round of the picture its ball covers: middle and radius, pixels.
    pub(in super::super) fn covers(&self, view: &View, size: (usize, usize)) -> Option<((f64, f64), f64)> {
        self.at(view, size)
    }

    fn draw(&self, img: &mut Rgb8, view: &View, pics: &Pictures) {
        let Some((at, r)) = self.at(view, img.size()) else {
            return;
        };
        let r = r.min(300.0);
        let art = pics.art(self.who);
        let look = BallOn {
            yaw: Some(pics.kit.yaw_at(art, self.from) + self.turn),
            roll: self.roll,
            big: true,
            ..BallOn::default()
        };
        let Some((_, _, ball)) = cut_out(pics.kit, art, (0.5, 0.5), r, &look) else {
            return;
        };
        let (sx, sy) = (
            self.squash.0 * (1.0 + 0.10 * self.flat),
            self.squash.1 * (1.0 + 0.02 * self.flat),
        );
        if sx <= 0.05 || sy <= 0.05 {
            return;
        }
        // its shadow on the glass
        let half = (ball.w / 2) as f64;
        let (w, h) = img.size();
        let to = |v: f64, n: usize| v.clamp(0.0, n as f64) as usize;
        for y in to(at.1 - half * sy, h)..to(at.1 + half * sy + 1.0, h) {
            for x in to(at.0 - half * sx, w)..to(at.0 + half * sx + 1.0, w) {
                let u = (x as f64 + 0.5 - at.0) / sx + half + 0.5;
                let v = (y as f64 + 0.5 - at.1) / sy + half + 0.5;
                if u < 0.0 || v < 0.0 || u as usize >= ball.w || v as usize >= ball.h {
                    continue;
                }
                let p = ball.px(u as usize, v as usize);
                if p[3] > 0 {
                    let own = [p[0], p[1], p[2]].map(f64::from);
                    img.mix(x as i32, y as i32, own, f64::from(p[3]) / 255.0);
                }
            }
        }
        if self.flat > 0.0 {
            pressed(img, at, (r * sx, r * sy), self.flat);
        }
    }
}

/// Where a ball at `at` lies on the glass, `k` flat: a pale round with a hard white edge, and light along its lower side.
fn pressed(img: &mut Rgb8, at: (f64, f64), (rx, ry): (f64, f64), k: f64) {
    let (ax, ay) = (0.66 * k.sqrt() * rx, 0.66 * k.sqrt() * ry);
    let (w, h) = img.size();
    let to = |v: f64, n: usize| v.clamp(0.0, n as f64) as i32;
    let line = (1.6 / ax.max(4.0)).max(0.022);
    for y in to(at.1 - ay - 2.0, h)..to(at.1 + ay + 3.0, h) {
        for x in to(at.0 - ax - 2.0, w)..to(at.0 + ax + 3.0, w) {
            let (u, v) = ((f64::from(x) + 0.5 - at.0) / ax, (f64::from(y) + 0.5 - at.1) / ay);
            let d = dmath::hypot(u, v);
            if d < 1.0 - line {
                img.mix(x, y, WHITE, 0.10);
            } else if d < 1.0 + line {
                img.mix(x, y, WHITE, 0.85);
            } else if d < 1.0 + 2.6 * line {
                img.mix(x, y, INK, 0.35);
            }
        }
    }
}

/// White cracks in the glass before the picture, like a star.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crack {
    /// Where it was struck, from 0 to 1 across and down the picture.
    pub at: (f64, f64),
    /// How far the longest go, in the picture's widths.
    pub r: f64,
    /// How far they have run, 0 to 1.
    pub u: f64,
    /// How much of them shows, 0 to 1.
    pub a: f64,
    pub seed: u32,
}

impl Crack {
    fn draw(&self, img: &mut Rgb8) {
        let (w, h) = img.size();
        let c = (self.at.0 * w as f64, self.at.1 * h as f64);
        star(img, c, self.r * w as f64, self.u, self.a, self.seed, 1.0);
    }
}

/// Cracks like a star round `c` on the screen, the longest `far` pixels, run `u` of their way, `thick` times as thick as on
/// the phone's glass.
pub(super) fn star(s: &mut dyn Surface, c: (f64, f64), far: f64, u: f64, a: f64, seed: u32, thick: f64) {
    const N: u64 = 11;
    if u <= 0.0 || a <= 0.0 || far < 2.0 {
        return;
    }
    let r = |i: u64, k: u64| rnd(u64::from(seed) * 131 + i, k);
    // each a crooked line out, in five stretches
    let ray = |i: u64| -> Vec<(f64, f64)> {
        let ang = (i as f64 + 0.7 * r(i, 1)) * dmath::TAU / N as f64;
        let long = far * (0.45 + 0.55 * r(i, 2));
        (0..=5u64)
            .map(|j| {
                let d = long * dmath::pow(j as f64 / 5.0, 1.25);
                let off = if j == 0 { 0.0 } else { (r(i, 10 + j) - 0.5) * 0.30 };
                (c.0 + d * dmath::cos(ang + off), c.1 + d * dmath::sin(ang + off))
            })
            .collect()
    };
    let rays: Vec<Vec<(f64, f64)>> = (0..N).map(ray).collect();
    type At = (f64, f64);
    let mut lines: Vec<(At, At, f64)> = Vec::new();
    let reach = 5.0 * u;
    for (i, pts) in rays.iter().enumerate() {
        for (j, q) in pts.windows(2).enumerate() {
            let k = (reach - j as f64).clamp(0.0, 1.0);
            if k > 0.0 {
                let end = (lerp(q[0].0, q[1].0, k), lerp(q[0].1, q[1].1, k));
                lines.push((q[0], end, thick * (3.4 - 0.55 * j as f64).max(1.0)));
            }
        }
        // a splinter between two of them, now and then
        let next = &rays[(i + 1) % rays.len()];
        for j in 1..4 {
            if r(i as u64, 30 + j as u64) < 0.34 && reach > j as f64 + 0.5 {
                lines.push((pts[j], next[j], thick * 1.2));
            }
        }
    }
    for &(p, q, w) in &lines {
        px::line(
            s,
            (p.0 + 1.0, p.1 + 1.5),
            (q.0 + 1.0, q.1 + 1.5),
            w + 1.0,
            INK,
            0.55 * a,
        );
    }
    for &(p, q, w) in &lines {
        px::line(s, p, q, w, WHITE, a);
    }
    // where it was struck the glass is white
    px::disc(s, c, 0.07 * far * seg(u, 0.0, 0.2), WHITE, 0.9 * a);
}

/// What the picture is worked over with.
pub(in super::super) struct Shown<'a> {
    pub view: &'a View,
    pub geo: &'a Geo,
    pub pics: Pictures<'a>,
    /// The pixels that keep their colour ([`Fx::grey`]).
    pub kept: &'a [bool],
    /// The video's own time, which the flicker follows.
    pub t: f64,
}

impl Tricks {
    /// Works over the finished world `img`.
    pub(in super::super) fn over(&self, img: &mut Rgb8, on: &Shown) {
        let flick = (on.t * 20.0).floor().max(0.0) as u64;
        if self.grey > 0.0 {
            grey(img, self.grey.min(1.0), on.kept);
        }
        if !self.tears.is_empty() {
            let was = img.clone();
            for t in &self.tears {
                torn(img, &was, t, on, flick);
            }
        }
        if self.tape > 0.0 {
            tape(img, self.tape.min(1.0), on.t, flick);
        }
        if self.apart.abs() >= 0.5 {
            apart(img, self.apart);
        }
        if self.snow > 0.0 {
            snow(img, self.snow.min(1.0), on.t, flick);
        }
        for v in &self.viewers {
            v.draw(img, on.view, &on.pics);
        }
        for c in &self.cracks {
            c.draw(img);
        }
    }
}

/// How bright a pixel is to the eye.
fn luma(p: &[u8]) -> f64 {
    0.30 * f64::from(p[0]) + 0.59 * f64::from(p[1]) + 0.11 * f64::from(p[2])
}

/// A colour turned `k` grey: a cool one, like an old photograph's.
pub(in super::super) fn greyed(col: V3, k: f64) -> V3 {
    let l = 0.30 * col[0] + 0.59 * col[1] + 0.11 * col[2];
    mix(col, [0.94 * l, 0.97 * l, 1.05 * l], k)
}

fn grey(img: &mut Rgb8, k: f64, kept: &[bool]) {
    for (i, p) in img.data.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        if kept.get(i).copied().unwrap_or(false) {
            continue;
        }
        let col = greyed([p[0], p[1], p[2]].map(f64::from), k);
        *p = col.map(|v| v.round().clamp(0.0, 255.0) as u8);
    }
}

/// Slips a row of the picture `was` to one side on `img`.
fn torn(img: &mut Rgb8, was: &Rgb8, tear: &Tear, on: &Shown, flick: u64) {
    let (w, h) = img.size();
    let g = on.geo;
    let y = g.tc(0.0, tear.row).1;
    let half = 0.5 * Geo::SQ;
    // (cut at the height of the balls' middles, so they are on it)
    let at = |x: f64, y: f64| on.view.to_screen(x, y, Geo::BALL_R);
    let (x0, x1) = (g.x0, g.x1());
    let ends = [at(x0, y - half), at(x1, y - half), at(x0, y + half), at(x1, y + half)];
    if ends.iter().any(|p| !(p.0.is_finite() && p.1.is_finite())) || tear.by.abs() < 1e-3 {
        return;
    }
    let (top, foot) = (ends[0].1.round(), ends[2].1.round());
    let to = |v: f64| v.clamp(0.0, h as f64) as usize;
    for py in to(top)..to(foot) {
        let k = (py as f64 + 0.5 - top) / (foot - top);
        let (l, r) = (lerp(ends[0].0, ends[2].0, k), lerp(ends[1].0, ends[3].0, k));
        let span = r - l;
        let by = tear.by * span * Geo::SQ / (x1 - x0);
        let rim = (py as f64 - top).min(foot - 1.0 - py as f64);
        for x in l.max(0.0) as usize..(r.max(0.0) as usize).min(w) {
            let u = l + (x as f64 + 0.5 - l - by).rem_euclid(span);
            let noise = rnd(flick * 977 + py as u64, (x / 5) as u64);
            let col: [u8; 3] = if rim < 1.0 {
                // along the tear: a dark line with white sparks on it
                if noise > 0.62 { [236, 240, 250] } else { [16, 12, 26] }
            } else if u >= 0.0 && (u as usize) < w {
                let p = was.px(u as usize, py);
                [p[0], p[1], p[2]]
            } else {
                // (from beside the picture: snow)
                [(noise * 200.0) as u8; 3]
            };
            img.px_mut(x, py).copy_from_slice(&col);
        }
    }
}

/// Red to one side and blue to the other, `by` pixels.
fn apart(img: &mut Rgb8, by: f64) {
    let (w, h) = img.size();
    let d = by.round() as i32;
    let mut row: Vec<u8> = vec![0; 3 * w];
    for y in 0..h {
        row.copy_from_slice(img.row(y));
        let from = |x: i32| x.clamp(0, w as i32 - 1) as usize;
        for x in 0..w {
            let p = img.px_mut(x, y);
            p[0] = row[3 * from(x as i32 + d)];
            p[2] = row[3 * from(x as i32 - d) + 2];
        }
    }
}

/// Grey snow in stripes that flicker, `k` of the picture.
fn snow(img: &mut Rgb8, k: f64, t: f64, flick: u64) {
    let (w, h) = img.size();
    // stripes that crawl up the picture, each thick with snow or thin
    let crawl = (t * 90.0) as usize;
    for y in 0..h / 2 {
        let at = 2 * y + crawl;
        let (i, v) = (at / 46, (at % 46) as f64 / 46.0);
        let own = rnd(i as u64 * 7 + 3, flick / 2);
        let thick = if v < 0.25 + 0.6 * own { 0.62 } else { 0.10 };
        let thick = thick * k;
        for x in 0..w / 2 {
            let n = rnd(flick * 4099 + y as u64, x as u64);
            if n >= thick {
                continue;
            }
            let lit = rnd(flick * 31 + x as u64, y as u64);
            let g = if lit < 0.42 { 20.0 } else { 120.0 + 130.0 * lit };
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                img.mix((2 * x + dx) as i32, (2 * y + dy) as i32, [g, g, 1.03 * g], 0.86);
            }
        }
    }
}

/// The marks of a tape that runs backwards, `k` strong: the picture shakes, two bands of it tear into lines that slip aside
/// under white dashes, and its foot is bent.
fn tape(img: &mut Rgb8, k: f64, t: f64, flick: u64) {
    let (w, h) = img.size();
    let was = img.clone();
    let shake = ((rnd(flick, 1) - 0.5) * 5.0 * k).round();
    // where the bands are: they run down the picture
    let high = 0.085 * h as f64;
    let bands = [0.0, 0.47].map(|o| ((0.55 * t + o).rem_euclid(1.0)) * (h as f64 + 2.0 * high) - high);
    for y in 0..h {
        let near = bands
            .iter()
            .map(|b| 1.0 - ((y as f64 - b) / (0.5 * high)).abs())
            .fold(0.0, f64::max);
        let foot = seg(y as f64, 0.955 * h as f64, h as f64);
        let line = rnd(flick * 53 + (y / 3) as u64, 2) - 0.5;
        let slip = (near * line * 46.0 + foot * 30.0 + if near > 0.0 { 6.0 * near } else { 0.0 }) * k;
        let from_y = (y as f64 + shake).clamp(0.0, h as f64 - 1.0) as usize;
        for x in 0..w {
            let u = (x as f64 + slip).clamp(0.0, w as f64 - 1.0) as usize;
            let p = was.px(u, from_y);
            let mut col = [p[0], p[1], p[2]].map(f64::from);
            // a little of its colour is lost, and every third line is darker
            let l = luma(p);
            col = mix(col, [l, l, l], 0.35 * k);
            if y % 3 == 2 {
                col = col.map(|v| v * (1.0 - 0.16 * k));
            }
            img.px_mut(x, y)
                .copy_from_slice(&col.map(|v| v.clamp(0.0, 255.0) as u8));
        }
        if near > 0.0 {
            // dashes of white, longest in the band's middle
            for i in 0..7u64 {
                let seed = flick * 211 + (y / 2) as u64 * 17 + i;
                if rnd(seed, 3) > 0.25 + 0.5 * near {
                    continue;
                }
                let x = rnd(seed, 4) * w as f64;
                let long = 6.0 + 70.0 * near * rnd(seed, 5);
                for dx in 0..long as i32 {
                    img.mix(x as i32 + dx, y as i32, WHITE, 0.85 * k * (0.4 + 0.6 * near));
                }
            }
        }
    }
}

impl Fx<'_> {
    /// The whole picture turns grey, `k` of the way, but for the fighters in `keep` with their rings and bars, and for what
    /// is drawn through [`Fx::keep`]. (The numbers, a special's name and the top bar are never grey.)
    pub fn grey(&mut self, k: f64, keep: &[usize]) {
        let tricks = &mut self.out.tricks;
        tricks.grey = tricks.grey.max(k);
        tricks.keeps.extend(keep);
    }

    /// What `draw` puts in the air keeps its colour in a grey picture: `fx.keep(|fx| fx.tool(plunger))`.
    pub fn keep(&mut self, draw: impl FnOnce(&mut Self)) {
        let from = self.out.air.len();
        draw(self);
        let at: Vec<P3> = self.out.air[from..].iter().map(|a| a.at).collect();
        self.out.tricks.kept.extend(at);
    }

    /// Every lamp, the LED wall and the crowd stand still as they were at second `t`.
    pub fn lights_stand(&mut self, t: f64) {
        self.out.tricks.still = Some(t);
    }

    /// The world as it was at second `t` instead of now, with everybody, their bars and numbers and what they played: a `t`
    /// that runs back is a tape that runs backwards. What this move itself draws in the air is not seen meanwhile.
    pub fn play_again(&mut self, t: f64) {
        self.out.tricks.again = Some(t);
    }

    /// The marks of a tape that runs too fast, `k` strong: a shake, and white lines that tear the picture.
    pub fn tape(&mut self, k: f64) {
        let tricks = &mut self.out.tricks;
        tricks.tape = tricks.tape.max(k);
    }

    /// Snow in stripes over the picture, `k` thick, 0 to 1.
    pub fn snow(&mut self, k: f64) {
        let tricks = &mut self.out.tricks;
        tricks.snow = tricks.snow.max(k);
    }

    /// The picture's red and its blue `px` pixels apart (3 is much).
    pub fn apart(&mut self, px: f64) {
        self.out.tricks.apart = px;
    }

    /// A row of squares torn off and slipped to one side: see [`Tear`].
    pub fn tear(&mut self, tear: Tear) {
        self.out.tricks.tears.push(tear);
    }

    /// A fighter that comes at whoever watches: see [`Viewer`].
    pub fn viewer(&mut self, viewer: Viewer) {
        self.out.tricks.viewers.push(viewer);
    }

    /// Cracks in the glass before the picture: see [`Crack`].
    pub fn crack(&mut self, crack: Crack) {
        self.out.tricks.cracks.push(crack);
    }
}

/// The pixels of a picture that keep their colour, while it is painted.
#[derive(Debug, Default)]
pub(in super::super) struct Kept {
    /// By pixel: how deep the kept thing on it is.
    deep: Vec<f32>,
}

impl Kept {
    /// Notes every pixel that has changed from `was` to `now`, `depth` deep now: a kept thing was drawn there.
    pub fn note(&mut self, was: &Img<u8>, now: &Img<u8>, depth: &Img<f32>) {
        self.deep.resize(depth.data.len(), f32::NAN);
        let (was, now) = (was.data.as_chunks::<3>().0, now.data.as_chunks::<3>().0);
        for (i, (a, b)) in was.iter().zip(now).enumerate() {
            if a != b {
                self.deep[i] = depth.data[i];
            }
        }
    }

    /// The pixels where it is still the nearest thing on a picture `depth` deep.
    pub fn left(&self, depth: &Img<f32>) -> Vec<bool> {
        let mut on = vec![false; depth.data.len()];
        for ((on, &k), &z) in on.iter_mut().zip(&self.deep).zip(&depth.data) {
            *on = k == z;
        }
        on
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::fixtures::{art, picture, recorded};
    use super::*;

    /// Nothing asked for is nothing done, what keeps its colour keeps it, and a row slipped by nothing or by a whole stage is
    /// where it was.
    #[test]
    fn a_picture_changes_only_as_asked() {
        let m = &recorded()[0];
        let pic = picture(m, art(m));
        let (x, y, _) = pic.geo.whole();
        let view = pic.geo.view((x, y, 1.0), (0.0, 0.0));
        let was = pic.frame(900);
        let kept: Vec<bool> = (0..was.w * was.h).map(|i| i % 7 == 0).collect();
        let worked = |tricks: &Tricks| {
            let mut img = was.clone();
            let on = Shown {
                view: &view,
                geo: &pic.geo,
                pics: pic.pictures(),
                kept: &kept,
                t: 15.0,
            };
            tricks.over(&mut img, &on);
            img
        };
        assert!(worked(&Tricks::default()) == was);
        let grey = worked(&Tricks {
            grey: 1.0,
            ..Tricks::default()
        });
        for (i, (a, b)) in (was.data.as_chunks::<3>().0.iter().zip(grey.data.as_chunks::<3>().0)).enumerate() {
            let apart = b[0].abs_diff(b[1]).max(b[1].abs_diff(b[2]));
            assert!(if kept[i] { a == b } else { apart < 24 }, "{i}: {a:?} {b:?}");
        }
        let still = Tricks {
            tears: vec![Tear { row: 2.0, by: 0.0 }],
            ..Tricks::default()
        };
        assert!(worked(&still) == was);
        for tricks in [
            Tricks {
                snow: 0.5,
                ..Tricks::default()
            },
            Tricks {
                tape: 0.5,
                ..Tricks::default()
            },
            Tricks {
                apart: 3.0,
                ..Tricks::default()
            },
            Tricks {
                tears: vec![Tear { row: 2.0, by: 1.5 }],
                ..Tricks::default()
            },
        ] {
            assert!(worked(&tricks) != was, "{tricks:?}");
        }
    }

    /// A fighter that flies at the viewer starts as its ball and ends as big as asked.
    #[test]
    fn a_viewer_grows_from_its_ball() {
        let geo = Geo::new(6);
        let (x, y, _) = geo.whole();
        let view = geo.view((x, y, 1.0), (0.0, 0.0));
        let from = (250.0, 250.0, Geo::BALL_R);
        let at = |u: f64| {
            Viewer::new(0, from, u)
                .covers(&view, (360, 640))
                .expect("on the screen")
        };
        let (first, last) = (at(0.0), at(1.0));
        let s = view.to_screen(from.0, from.1, from.2);
        assert!((first.0.0 - s.0).abs() < 1e-9 && (first.0.1 - s.1).abs() < 1e-9);
        assert!((last.0.0 - 180.0).abs() < 1e-9 && (last.1 - 90.0).abs() < 1e-9);
        let sizes: Vec<f64> = (0..=10).map(|i| at(f64::from(i) / 10.0).1).collect();
        assert!(sizes.windows(2).all(|w| w[0] < w[1]), "{sizes:?}");
    }
}
