//! The stagehands: little men in white overalls and flat caps, a thin one and a fat one, drawn as cut-outs that face the
//! camera, standing on their feet in the ring. [`Cel`] is the small picture one is drawn on before it is inked and pasted.

use bf_core::dmath;
use bf_picture::bold::px::{self, Surface};
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::look::FrameCtx;
use bf_picture::raster::Frame;
use bf_picture::scene::to_world;

use super::flat::{INK, P2, mix, scale};

/// A small picture that is inked round what is drawn on it. Its origin is `o`.
pub(super) struct Cel {
    w: usize,
    h: usize,
    o: (f64, f64),
    px: Vec<[f32; 4]>,
}

impl Surface for Cel {
    fn size(&self) -> (usize, usize) {
        (self.w, self.h)
    }
    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return;
        }
        let q = &mut self.px[y as usize * self.w + x as usize];
        let a = if q[3] > 0.0 { a as f32 } else { 1.0 };
        for c in 0..3 {
            q[c] += (col[c] as f32 - q[c]) * a;
        }
        q[3] = 1.0;
    }
    fn add(&mut self, _x: i32, _y: i32, _col: V3, _a: f64) {}
    fn dim(&mut self, _x: i32, _y: i32, _k: f64) {}
    fn grey(&mut self, _x: i32, _y: i32, _k: f64) {}
}

impl Cel {
    pub(super) fn new(w: usize, h: usize, o: (f64, f64)) -> Cel {
        Cel {
            w,
            h,
            o,
            px: vec![[0.0; 4]; w * h],
        }
    }

    fn p(&self, q: (f64, f64)) -> (f64, f64) {
        (self.o.0 + q.0, self.o.1 - q.1)
    }

    pub(super) fn disc(&mut self, c: (f64, f64), r: f64, col: V3) {
        let c = self.p(c);
        px::disc(self, c, r, col, 1.0);
    }

    pub(super) fn oval(&mut self, c: (f64, f64), rx: f64, ry: f64, col: V3) {
        let pts: Vec<(f64, f64)> = (0..20)
            .map(|i| {
                let th = dmath::TAU * f64::from(i) / 20.0;
                self.p((c.0 + rx * dmath::cos(th), c.1 + ry * dmath::sin(th)))
            })
            .collect();
        px::poly(self, &pts, col, 1.0);
    }

    pub(super) fn line(&mut self, a: (f64, f64), b: (f64, f64), w: f64, col: V3) {
        let (a, b) = (self.p(a), self.p(b));
        px::line(self, a, b, w, col, 1.0);
    }

    pub(super) fn poly(&mut self, pts: &[(f64, f64)], col: V3) {
        let pts: Vec<(f64, f64)> = pts.iter().map(|&q| self.p(q)).collect();
        px::poly(self, &pts, col, 1.0);
    }

    pub(super) fn dot(&mut self, c: (f64, f64), col: V3) {
        let c = self.p(c);
        self.mix(c.0.floor() as i32, c.1.floor() as i32, col, 1.0);
    }

    /// The ink round it.
    fn ink(&mut self) {
        let solid: Vec<bool> = self.px.iter().map(|q| q[3] > 0.5).collect();
        for y in 0..self.h {
            for x in 0..self.w {
                let i = y * self.w + x;
                if solid[i] {
                    continue;
                }
                let near = (x > 0 && solid[i - 1])
                    || (x + 1 < self.w && solid[i + 1])
                    || (y > 0 && solid[i - self.w])
                    || (y + 1 < self.h && solid[i + self.w]);
                if near {
                    self.px[i] = [INK[0] as f32, INK[1] as f32, INK[2] as f32, 1.0];
                }
            }
        }
    }

    /// Inks it and puts it into the frame with its origin at the screen point `at`, `z` from the camera; nothing of it
    /// shows below the row `floor`.
    pub(super) fn paste(mut self, fr: &mut Frame, at: (f64, f64), z: f64, shade: f64, floor: Option<f64>) {
        self.ink();
        let (dx, dy) = ((at.0 - self.o.0).round() as i64, (at.1 - self.o.1).round() as i64);
        for y in 0..self.h {
            for x in 0..self.w {
                let q = self.px[y * self.w + x];
                let (sx, sy) = (x as i64 + dx, y as i64 + dy);
                if q[3] < 0.5
                    || sx < 0
                    || sy < 0
                    || sx >= W as i64
                    || sy >= H as i64
                    || floor.is_some_and(|f| sy as f64 >= f)
                {
                    continue;
                }
                let i = sy as usize * W + sx as usize;
                if f64::from(fr.dep.data[i]) < z - 0.3 {
                    continue;
                }
                for (out, c) in fr.pil.data[i * 3..i * 3 + 3].iter_mut().zip(q) {
                    *out = (f64::from(c) * shade).clamp(0.0, 255.0) as u8;
                }
                fr.dep.data[i] = z as f32;
            }
        }
    }
}

/// How a man stands.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pose {
    /// Walking: how far through his steps he is (radians); `None` when he stands.
    pub(super) step: Option<f64>,
    /// Where his hands are, in pixels from his feet (right, up), at the size the ring's middle has.
    pub(super) hands: [(f64, f64); 2],
    /// Where he looks: -1 left, 1 right; up.
    pub(super) look: (f64, f64),
    /// Eyes wide, mouth open.
    pub(super) scared: bool,
    /// How high his cap has jumped, in pixels.
    pub(super) cap: f64,
    /// How far he leans to the right, in pixels at his head.
    pub(super) lean: f64,
    /// Flat on his face, sliding right (1) or left (-1).
    pub(super) flat: Option<f64>,
}

impl Default for Pose {
    fn default() -> Pose {
        Pose {
            step: None,
            hands: [(-7.0, 14.0), (7.0, 14.0)],
            look: (0.0, 0.0),
            scared: false,
            cap: 0.0,
            lean: 0.0,
            flat: None,
        }
    }
}

const WHITE: V3 = [246.0, 242.0, 230.0];
const FOLD: V3 = [196.0, 196.0, 204.0];
const SKIN: V3 = [246.0, 192.0, 152.0];
const HAIR: V3 = [70.0, 40.0, 30.0];
const BOOT: V3 = [60.0, 44.0, 48.0];

/// Draws a man with his feet at `at` in the ring, `h` above the floor (below it, the floor hides him). `fat`: which of the two;
/// `scarf`: the colour of his neckerchief and cap.
#[allow(clippy::too_many_arguments)]
pub(super) fn man(fr: &mut Frame, f: &FrameCtx<'_>, at: P2, h: f64, fat: bool, scarf: V3, pose: &Pose, size: f64) {
    let world = to_world(at[0], at[1], h);
    let c = f.cam.to_cam(&[world, to_world(at[0], at[1], 0.0)]);
    if c[0][2] < 1.0 {
        return;
    }
    let s = f.cam.proj(&c);
    let k = f.cam.f / c[1][2] / 36.0 * size;
    let mut cel = Cel::new(120, 110, (60.0, 84.0));
    let q = |x: f64, y: f64| (x * k, y * k);
    let up = |(x, y): (f64, f64)| (x * k, y * k);
    let cap = mix(scarf, INK, 0.35);
    if let Some(side) = pose.flat {
        // flat on his belly: head to `side`, boots kicking up behind
        let kick = pose.step.map_or(0.0, |p| 3.0 * dmath::sin(p));
        let r = if fat { 9.0 } else { 6.5 };
        cel.line(q(-side * 8.0, 4.0), q(-side * 19.0, 9.0 + kick), 5.0 * k, WHITE);
        cel.line(q(-side * 8.0, 3.0), q(-side * 20.0, 4.0 - kick * 0.4), 5.0 * k, FOLD);
        cel.disc(q(-side * 21.0, 10.0 + kick), 3.2 * k, BOOT);
        cel.disc(q(-side * 22.0, 4.5 - kick * 0.4), 3.2 * k, BOOT);
        cel.oval(q(0.0, 5.0), 12.0 * k, r * 0.75 * k, WHITE);
        cel.line(q(side * 8.0, 4.0), q(side * 22.0, 2.0), 4.0 * k, WHITE);
        cel.disc(q(side * 23.0, 2.0), 2.6 * k, SKIN);
        cel.disc(q(side * 14.0, 8.0), 6.0 * k, SKIN);
        cel.poly(
            &[
                q(side * 9.0, 11.5),
                q(side * 12.0, 15.0 + pose.cap),
                q(side * 19.0, 13.5 + pose.cap),
                q(side * 21.5, 10.5),
            ],
            cap,
        );
        cel.dot(q(side * 16.0, 8.0), INK);
        cel.dot(q(side * 16.0, 7.0), INK);
        cel.line(q(side * 15.0, 4.8), q(side * 19.0, 5.2), 2.0 * k, HAIR);
        cel.paste(fr, s[0], c[0][2], 1.0, None);
        return;
    }
    let (hip, top, neck) = if fat { (10.0, 27.0, 29.0) } else { (15.0, 32.0, 35.0) };
    let l = pose.lean;
    let bob = pose.step.map_or(0.0, |p| 1.6 * dmath::sin(p).abs());
    let body = |x: f64, y: f64| q(x + l * (y / 40.0), y + bob);
    // his legs
    let legs: [(f64, f64); 2] = pose.step.map_or([(-1.0, 0.0), (1.0, 0.0)], |p| {
        [
            (-0.4 + 1.6 * dmath::sin(p), 3.4 * dmath::cos(p).max(0.0)),
            (0.4 - 1.6 * dmath::sin(p), 3.4 * (-dmath::cos(p)).max(0.0)),
        ]
    });
    let wide = if fat { 5.2 } else { 3.4 };
    for (i, (dx, lift)) in legs.into_iter().enumerate() {
        let foot = (dx * wide, 2.0 + lift);
        let from = body(if i == 0 { -wide * 0.75 } else { wide * 0.75 }, hip + 1.0);
        cel.line(
            from,
            up(foot),
            if fat { 6.6 } else { 5.0 } * k,
            if i == 0 { FOLD } else { WHITE },
        );
        cel.line(
            up((foot.0 - 1.4, foot.1 - 0.6)),
            up((foot.0 + 1.6, foot.1 - 0.6)),
            3.8 * k,
            BOOT,
        );
    }
    // his body: overalls with a bib, a fold down one side
    if fat {
        cel.oval(body(0.0, 18.5), 11.0 * k, 10.5 * k, WHITE);
        cel.oval(body(-6.5, 17.0), 3.0 * k, 7.0 * k, FOLD);
        cel.oval(body(-3.5, 18.0), 3.6 * k, 9.0 * k, WHITE);
    } else {
        cel.poly(
            &[body(-6.0, hip), body(6.0, hip), body(6.6, top), body(-6.6, top)],
            WHITE,
        );
        cel.poly(
            &[body(-6.0, hip), body(-3.6, hip), body(-4.0, top), body(-6.6, top)],
            FOLD,
        );
    }
    cel.line(body(-2.6, top - 9.0), body(2.6, top - 9.0), 1.0, FOLD);
    cel.dot(body(-2.0, top - 4.0), scale(FOLD, 0.7));
    cel.dot(body(2.4, top - 4.0), scale(FOLD, 0.7));
    // his neckerchief
    cel.poly(
        &[body(-5.0, neck - 1.5), body(5.0, neck - 1.5), body(0.0, neck - 7.5)],
        scarf,
    );
    // his head
    let r = if fat { 7.2 } else { 6.2 };
    let hy = neck + r - 1.0;
    let hx = pose.look.0 * 1.2;
    cel.disc(body(hx, hy), r * k, SKIN);
    cel.disc(body(hx - r * 0.95, hy - 0.5), 1.8 * k, SKIN);
    cel.disc(body(hx + r * 0.95, hy - 0.5), 1.8 * k, SKIN);
    let (ex, ey) = (hx + pose.look.0 * 2.2, hy + 0.8 + pose.look.1 * 1.4);
    if pose.scared {
        for e in [-2.6, 2.6] {
            cel.disc(body(ex + e, ey + 0.6), 2.4 * k, [255.0, 255.0, 255.0]);
            cel.dot(body(ex + e + pose.look.0, ey + 0.6), INK);
            cel.dot(body(ex + e + pose.look.0, ey - 0.4), INK);
        }
        cel.oval(body(ex, hy - 4.4), 2.2 * k, 2.6 * k, [110.0, 20.0, 30.0]);
        cel.line(body(ex - 3.4, hy - 1.9), body(ex + 3.4, hy - 1.9), 1.8 * k, HAIR);
    } else {
        for e in [-2.3, 2.3] {
            cel.dot(body(ex + e, ey + 0.9), INK);
            cel.dot(body(ex + e, ey), INK);
        }
        // a moustache with its ends down
        cel.line(body(ex - 3.6, hy - 3.0), body(ex, hy - 2.0), 2.2 * k, HAIR);
        cel.line(body(ex + 3.6, hy - 3.0), body(ex, hy - 2.0), 2.2 * k, HAIR);
    }
    // his cap, that jumps
    let cy = hy + r * 0.35 + pose.cap;
    cel.poly(
        &[
            body(hx - r * 1.0, cy),
            body(hx - r * 0.95, cy + r * 0.6),
            body(hx - r * 0.3, cy + r * 0.95),
            body(hx + r * 0.5, cy + r * 0.9),
            body(hx + r * 1.05, cy + r * 0.45),
            body(hx + r * 1.0, cy),
        ],
        cap,
    );
    let brim = if pose.look.0 < -0.1 { -1.0 } else { 1.0 };
    cel.line(
        body(hx + brim * r * 0.2, cy + 0.2),
        body(hx + brim * r * 1.35, cy - 0.2),
        1.8 * k,
        scale(cap, 0.7),
    );
    // his arms
    let sh = if fat { 9.0 } else { 6.4 };
    for (i, hand) in pose.hands.into_iter().enumerate() {
        let from = body(if i == 0 { -sh } else { sh }, top - 3.0);
        let to = up((hand.0, hand.1 + bob));
        cel.line(from, to, 4.2 * k, if i == 0 { FOLD } else { WHITE });
        cel.disc(to, 2.8 * k, SKIN);
    }
    let floor = (h < 0.0).then_some(s[1].1 + 1.0);
    cel.paste(fr, s[0], c[1][2] - 0.1, 1.0, floor);
}
