//! The lit page (the Bar Fight look plan; look spike 2): one frame's world and the light it is drawn in.
//!
//! A frame's [`World`] holds its mood's light worked out for the camera: the key's pool aimed between the page's
//! middle and the camera's ([`Mood::follow`]), the key hanging off the pool's aim, a light in each side's colour
//! beyond each long edge of the page, the eye over the view's middle and the frame's emitters (point lights on or
//! over the page). Its stages mirror the kit's hooks:
//!
//! - [`World::backdrop`]: the lit page pass, the page and the desk round it lit per pixel and dithered in steps of 5
//!   as Boxing's canvas is. The paper's colours before light are the bare page's, bitten and scorched, and marked
//!   ([`Unlit`]); its edge is bevelled. The cover stands on it in relief ([`super::relief`]): its ink raised to
//!   its height, its normal leaning down its slope, glossy, singed near the bites; on the paper round it its shadow,
//!   cast away from the key, and its ambient occlusion. A fresh bite's ember adds its light on its rim
//!   ([`World::embers`]). Below zoom 1.2 a pixel whose footprint an edge crosses (the ink's, a bite's through the ink,
//!   the page's) is sampled twice each way; every other pixel once. The desk lies a little under the paper, lacquered
//!   wood with the page's soft drop shadow on it and the lights' sheen. The balls float [`HB`] over the paper: each
//!   casts a soft shadow away from the key, held close under it, and darkens the page round its middle
//!   ([`World::ball_shade`]), on the paper, the ink and the desk.
//! - [`World::over_world`]: what is drawn over the page as additive light.
//! - [`World::glows`]: the frame's glows.
//!
//! Until the kit draws Bar Fight, [`render`] runs the stages in the kit's frame order with Boxing's `post` and
//! `raster` functions: the backdrop, today's layers over it ([`today`]), `over_world`, the glows (each as strong as
//! the mood's [`Mood::glow_k`] makes it), the clip, the bloom, the grade, the vignette (the mood's) with the top scrim,
//! and the bytes.
//!
//! The light at a surface point `q` facing `n`, with its shadow and ambient occlusion (`ao`):
//!
//! ```text
//! pool  = spill + (1 - spill)(1 - smoothstep(pool.0, pool.1, |(x, y) - aim|))
//! light = amb (1 - ao) + key max(n.l, 0) pool (1 - 0.85 shadow)
//!       + each side: rgb max(n.v / |v|, 0) / (1 + (|v| / side_r)^2) side_k (1 - 0.4 ao)
//!       + each emitter: rgb (0.3 + 0.7 max(n.v / |v|, 0)) / (1 + (|v| / r)^2)
//! ```
//!
//! and a pixel is its colour before light times its light, plus what it emits. The ink stands at `NOTE_H height` (half
//! its height at least, for its light), its normal `(-BEVEL_K gx, -BEVEL_K gy, 1)` normalised from its height's
//! slope over half a unit, and adds its gloss and the side lights' rims, `h` the half vector between the key's
//! direction and the eye's:
//!
//! ```text
//! gloss = 255 key (max(n.h, 0)^50 1.25 tilt + max(n.h, 0)^400 0.55 + max(n.h, 0)^8 0.025) pool (1 - 0.85 shadow),
//!         tilt = smoothstep(0.02, 0.22, 1 - n.z)
//! rim   = each side: 255 rgb max(n.h_side, 0)^18 0.9 side_k / (1 + (d / side_r)^2)
//! ```
//!
//! with `h_side` the half vector between the side light's direction and straight up, `d` how far off it lies across
//! the page. On the paper a note's shadow is its soft copy looked up `0.8 NOTE_H d_key / key_z` toward the key,
//! `clamp((soft - 0.08) 1.7, 0, 1)`, and its ambient occlusion `0.55 soft` there. Space is the page's: x across and y
//! down in page units, z up from the paper.

use bf_barfight::page::{PAGE_H, PAGE_W};

use super::balls::{self, PageBall};
use super::bites::{self, EMBER_S, SINGED_INK};
use super::camera::to_page;
use super::relief::{BEVEL_K, Fields, INK_ALB, NOTE_H};
use super::shots::{self, Settled};
use super::{Draw, Mood, ShownBall, specials};
use crate::config::{BAYER, H, W, lerp, ss};
use crate::img::{Img, Rgb8};
use crate::raster::{self, Glow};
use crate::{np, post};

/// A ball's middle over the paper: the balls float, their bottoms clear of the raised ink.
pub(crate) const HB: f64 = 38.0;
/// How far a ball's shadow may fall from under it at the most, a share of the ball's drawn radius (the owner's "stay
/// pretty close to the fighters"), and where its penumbra starts and ends, shares of the shadow's own radius.
const CLOSE: f64 = 0.3;
const PENUMBRA: (f64, f64) = (0.45, 1.3);
/// A ball's ambient occlusion on the page: its strength right under the ball, and where it starts and ends (shares of
/// the ball's drawn radius); and the share of it the raised ink takes.
const BALL_AO: (f64, f64, f64) = (0.42, 0.1, 1.9);
const INK_AO: f64 = 0.7;
/// How far the desk lies under the paper.
const DESK_Z: f64 = -1.5;
/// The page's bevelled edge: how far in from the edge it runs, and how far its normal leans out there.
const BEVEL: (f64, f64) = (1.4, 0.9);
/// The page's drop shadow on the desk: how far the page is moved away from the key to cast it, how far out it fades,
/// and how dark it is at its darkest.
const DROP: (f64, f64, f64) = (10.0, 26.0, 0.75);
/// How much a full shadow takes of the key, and a full ambient occlusion of the side lights.
const SHADE: (f64, f64) = (0.85, 0.4);
/// The eye's height over the view's middle.
const EYE_Z: f64 = 1400.0;
/// A side light's strength over its colour's largest channel (Boxing's corner lights).
const SIDE_GAIN: f64 = 1.1;
/// The lit page's steps: Boxing's canvas is dithered in steps of 5.
const STEP: f64 = 5.0;
/// Boxing's post: the bloom's threshold and strength, the grade's contrast and saturation, the vignette's start, cap
/// and middle's height, and the top scrim's amount, top and span (`ring/frame.rs`).
const BLOOM: (f64, f64) = (225.0, 0.22);
const GRADE: (f64, f64) = (0.18, 1.18);
const VIGNETTE: (f64, f64, f64) = (0.55, 0.5, 0.47);
const SCRIM: (f64, f64, f64) = (0.45, 100.0, 90.0);
/// From this zoom up a pixel is sampled once; below it, twice each way where an edge crosses its footprint.
const FINE_Z: f64 = 1.2;
/// Where a pixel sampled twice each way takes its samples, across and down from its top left.
const QUARTERS: [(f64, f64); 4] = [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)];
/// The ink's height for its light at the least, a share of its full height.
const LOW: f64 = 0.5;
/// Half the step the ink's slope is taken over, in page units.
const SLOPE: f64 = 0.5;
/// The ink's gloss: the half vector's powers and strengths of its sharp highlight (where its bevel tilts toward the
/// key), its pin and its glaze; and where the tilt comes in.
const GLOSS: [(u32, f64); 3] = [(50, 1.25), (400, 0.55), (8, 0.025)];
const TILT: (f64, f64) = (0.02, 0.22);
/// A side light's rim on the ink: its power and strength.
const RIM: (u32, f64) = (18, 0.9);
/// A note's shadow on the paper: how far toward the key its soft copy is looked up, a share of how far its height
/// throws it; the soft copy's floor and gain. And its ambient occlusion's share of the soft copy.
const SHADOW: (f64, f64, f64) = (0.8, 0.08, 1.7);
const AO: f64 = 0.55;

/// A point light on or over the page: its page point and height, its light (a multiplier a channel) and its reach
/// in page units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Emitter {
    pub at: [f64; 3],
    pub rgb: [f64; 3],
    pub r: f64,
}

/// One frame's world: the frame being drawn and its light.
pub(crate) struct World<'a> {
    /// The frame: the picture, the picture's time and the camera.
    pub d: &'a Draw<'a>,
    /// The video's time, for the cards' parts of the world; `None` for the page alone.
    #[expect(
        dead_code,
        reason = "no part of the world is drawn on the video's time yet: the line-up sheet will be"
    )]
    pub card_t: Option<f64>,
    /// The mood the frame is lit in.
    pub mood: Mood,
    /// Where the key's pool is aimed, a page point.
    pub aim: (f64, f64),
    /// Where the key hangs.
    pub key: [f64; 3],
    /// The side lights, side A's (left of the page) and side B's (right): each one's point and light.
    pub sides: [([f64; 3], [f64; 3]); 2],
    /// The eye, over the view's middle, for the ink's gloss.
    pub eye: [f64; 3],
    /// The point lights on or over the page.
    pub emitters: Vec<Emitter>,
    /// The balls standing on the page, floating at [`HB`] and casting their shadows on it ([`balls::on_page`]).
    pub balls: Vec<PageBall>,
}

impl<'a> World<'a> {
    /// The world of the frame `d`, at the video's time `card_t` for the cards' parts (`None` for the page alone): the
    /// picture's mood worked out for the frame's camera, no emitters, and the balls standing on the page.
    pub(crate) fn new(d: &'a Draw<'a>, card_t: Option<f64>) -> World<'a> {
        let mood = d.pic.art.mood;
        let (cx, cy, _) = d.view;
        let aim = (lerp(PAGE_W / 2.0, cx, mood.follow), lerp(PAGE_H / 2.0, cy, mood.follow));
        let key = [aim.0 + mood.key_off[0], aim.1 + mood.key_off[1], mood.key_off[2]];
        // each side's colour over its largest channel, as Boxing's corner lights (a black side lights nothing)
        let side = |k: usize| {
            let col = d.pic.art.colors[k].map(f64::from);
            let top = col[0].max(col[1]).max(col[2]).max(1.0);
            col.map(|c| c / top * SIDE_GAIN)
        };
        let sides = [
            ([-mood.side_out, PAGE_H / 2.0, mood.side_h], side(0)),
            ([PAGE_W + mood.side_out, PAGE_H / 2.0, mood.side_h], side(1)),
        ];
        World {
            d,
            card_t,
            mood,
            aim,
            key,
            sides,
            eye: [cx, cy, EYE_Z],
            emitters: Vec::new(),
            balls: balls::on_page(d),
        }
    }

    /// The lit page pass into `arr` (360 x 640 RGB, 0 to 255 a channel before the clip): each pixel the page lit (the
    /// raised ink, or the paper in the ink's shadow) with the fresh bites' embers on it, or the desk where the page
    /// does not reach, dithered in steps of 5. Below zoom 1.2 a pixel whose corners lie on different ground (the desk,
    /// the paper or the ink) is the mean of four samples, twice each way; any other pixel is its middle's.
    pub(crate) fn backdrop(&self, arr: &mut Img<f32>) {
        let unlit = Unlit::new(self, true);
        let embers = self.embers();
        let view = self.d.view;
        // what lies under each pixel's corners, where pixels are sampled finer
        let corners = (view.2 < FINE_Z).then(|| {
            let mut under = Vec::with_capacity((W + 1) * (H + 1));
            for sy in 0..=H {
                for sx in 0..=W {
                    let (x, y) = to_page(view, sx as f64, sy as f64);
                    under.push(unlit.under(x, y));
                }
            }
            under
        });
        for sy in 0..H {
            for sx in 0..W {
                let a = unlit.paper.px(sx, sy);
                let (paper, ink) = ([a[0], a[1], a[2]].map(f64::from), unlit.ink(sx, sy));
                let split = corners.as_ref().is_some_and(|under| {
                    let at = |i: usize, j: usize| under[j * (W + 1) + i];
                    let k = at(sx, sy);
                    at(sx + 1, sy) != k || at(sx, sy + 1) != k || at(sx + 1, sy + 1) != k
                });
                let mut col = if split {
                    let mut sum = [0.0; 3];
                    for (fx, fy) in QUARTERS {
                        let (x, y) = to_page(view, sx as f64 + fx, sy as f64 + fy);
                        for (s, c) in sum.iter_mut().zip(self.sample(&unlit.fields, x, y, paper, ink)) {
                            *s += c;
                        }
                    }
                    sum.map(|s| s * 0.25)
                } else {
                    let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
                    self.sample(&unlit.fields, x, y, paper, ink)
                };
                let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
                if let Some(embers) = embers.as_ref().filter(|_| on_page(x, y)) {
                    for (c, e) in col.iter_mut().zip(embers[sy * W + sx]) {
                        *c += e;
                    }
                }
                let bayer = BAYER[sy % 4][sx % 4];
                for (o, c) in arr.px_mut(sx, sy).iter_mut().zip(col) {
                    *o = np::floor_dither_step(c, STEP, bayer) as f32;
                }
            }
        }
    }

    /// The page rectangle a frame reads the relief in: what the camera sees, and round it as far as a note's shadow is
    /// looked up toward the key (from the corner furthest from it) and the ink's slope beside a point.
    fn seen(&self) -> [f64; 4] {
        let view = self.d.view;
        let (x0, y0) = to_page(view, 0.0, 0.0);
        let (x1, y1) = to_page(view, W as f64, H as f64);
        let far = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)]
            .iter()
            .map(|&(x, y)| ((x - self.key[0]) * (x - self.key[0]) + (y - self.key[1]) * (y - self.key[1])).sqrt())
            .fold(0.0, f64::max);
        let pad = self.thrown(far) + SLOPE + 1.0;
        [x0 - pad, y0 - pad, x1 + pad, y1 + pad]
    }

    /// How far toward the key a note's soft copy is looked up for its shadow on the paper `dk` from under the key.
    fn thrown(&self, dk: f64) -> f64 {
        SHADOW.0 * NOTE_H * dk / self.key[2].max(1e-6)
    }

    /// The page at the page point (`x`, `y`), lit, the relief's fields `f` standing on it: the raised ink where they
    /// hold ink there, its colour before light `ink`, or else the paper, its colour before light `paper`; the desk off
    /// the page.
    fn sample(&self, f: &Fields, x: f64, y: f64, paper: [f64; 3], ink: [f64; 3]) -> [f64; 3] {
        if !on_page(x, y) {
            self.desk(x, y)
        } else if f.ink(x, y) {
            self.ink(f, x, y, ink)
        } else {
            self.paper(f, x, y, paper)
        }
    }

    /// The light the fresh bites give off on the page, a screen pixel at a time (row by row): each tear's ember on its
    /// rim in its shooter's colour while it is fresh ([`bites::glow`], on the edge of the tear's bites together).
    /// `None` while no bite is fresh.
    pub(crate) fn embers(&self) -> Option<Vec<[f64; 3]>> {
        let (d, p) = (self.d, self.d.p);
        let mut out: Option<Vec<[f64; 3]>> = None;
        for tear in (d.pic.scene.bites.tears_done(p)).filter(|tear| p < tear.t() + EMBER_S) {
            let (t, col) = (tear.t(), d.color(tear.side()));
            let out = out.get_or_insert_with(|| vec![[0.0; 3]; W * H]);
            tear.on_screen(d.view, bites::GLOW, |sx, sy, _, _, e, _| {
                for (o, g) in out[sy * W + sx].iter_mut().zip(bites::glow(e, t, p, col)) {
                    *o += g;
                }
            });
        }
        out
    }

    /// What is drawn over the page as additive light, into `arr`. Nothing yet: today's layers are drawn over the lit
    /// page as they are ([`today`]).
    pub(crate) fn over_world(&self, _arr: &mut Img<f32>) {}

    /// The frame's glows, added to `out` at their own strength ([`render`] makes each as strong as the mood's
    /// `glow_k`). None yet.
    pub(crate) fn glows(&self, _out: &mut Vec<Glow>) {}

    /// How much of the key reaches the page point (`x`, `y`): all of it within the pool's first radius round its aim,
    /// falling to the spill's share from its second out.
    fn pool(&self, x: f64, y: f64) -> f64 {
        let (dx, dy) = (x - self.aim.0, y - self.aim.1);
        let m = &self.mood;
        m.spill + (1.0 - m.spill) * (1.0 - ss(m.pool.0, m.pool.1, (dx * dx + dy * dy).sqrt()))
    }

    /// The light on the surface point `q` facing `n` (a unit normal), with its `shadow` from the key and its ambient
    /// occlusion `ao` (each 0 to 1): a multiplier a channel; with the key's direction from `q` and how much of the key
    /// is open to it (its pool, less its shadow).
    fn light(&self, q: [f64; 3], n: [f64; 3], shadow: f64, ao: f64) -> ([f64; 3], [f64; 3], f64) {
        let m = &self.mood;
        let l = norm3(sub3(self.key, q));
        let open = self.pool(q[0], q[1]) * (1.0 - SHADE.0 * shadow);
        let lit = dot3(n, l).max(0.0) * open;
        let mut light: [f64; 3] = std::array::from_fn(|c| m.amb[c] * (1.0 - ao) + m.key[c] * lit);
        for (at, rgb) in &self.sides {
            let v = sub3(*at, q);
            let d = dot3(v, v).sqrt().max(1e-6);
            let r = d / m.side_r;
            let w = (dot3(n, v) / d).max(0.0) / (1.0 + r * r) * m.side_k * (1.0 - SHADE.1 * ao);
            for (o, c) in light.iter_mut().zip(rgb) {
                *o += c * w;
            }
        }
        for e in &self.emitters {
            let v = sub3(e.at, q);
            let d = dot3(v, v).sqrt().max(1e-6);
            let r = d / e.r;
            let w = (0.3 + 0.7 * (dot3(n, v) / d).max(0.0)) / (1.0 + r * r);
            for (o, c) in light.iter_mut().zip(e.rgb) {
                *o += c * w;
            }
        }
        (light, l, open)
    }

    /// The paper at the page point (`x`, `y`), its colour before light `alb`, the relief's fields `f` standing on it:
    /// lit, its edge bevelled, in the notes' shadow (their soft copy looked up toward the key as far as their height
    /// throws it) and the balls' ([`World::ball_shade`]), and the darker of their ambient occlusions.
    fn paper(&self, f: &Fields, x: f64, y: f64, alb: [f64; 3]) -> [f64; 3] {
        let (dx, dy) = (self.key[0] - x, self.key[1] - y);
        let dk = (dx * dx + dy * dy).sqrt().max(1e-6);
        let off = self.thrown(dk);
        let soft = f.soft(x + dx / dk * off, y + dy / dk * off);
        let shadow = ((soft - SHADOW.1) * SHADOW.2).clamp(0.0, 1.0);
        let (ball, ball_ao) = self.ball_shade(x, y, 0.0);
        let ao = (AO * f.soft(x, y)).max(ball_ao);
        let (light, _, _) = self.light([x, y, 0.0], bevel(x, y), shadow.max(ball), ao);
        std::array::from_fn(|c| alb[c] * light[c])
    }

    /// The floating balls' shade on the page at the point (`x`, `y`) at the height `h` (the paper, the raised ink or
    /// the desk): the darkest of their shadows from the key, and of their ambient occlusions, each 0 to 1. A ball's
    /// shadow is a soft disc a little wider than the ball, pushed away from the key as far as the ball's float throws
    /// it but never more than [`CLOSE`] of the ball's radius, so it stays under the ball; its occlusion is a soft halo
    /// round its middle, as deep as the point lies under the ball. `R` is the ball's drawn radius in page units:
    ///
    /// ```text
    /// k = (HB - h) / (key_z - HB)      off = min(|ball - key_xy| k, CLOSE R)      rs = R (key_z - h) / (key_z - HB)
    /// centre = ball + unit(ball - key_xy) off      (no offset when the ball is under the key)
    /// shadow = 1 - smoothstep(0.45 rs, 1.3 rs, |p - centre|)
    /// ao     = 0.42 (1 - smoothstep(0.1 R, 1.9 R, |p - ball|)) (1 - h / HB)
    /// ```
    fn ball_shade(&self, x: f64, y: f64, h: f64) -> (f64, f64) {
        let z = self.d.z();
        let [kx, ky, kz] = self.key;
        let span = (kz - HB).max(1e-6);
        let (throw, grow, deep) = ((HB - h) / span, (kz - h) / span, 1.0 - h / HB);
        let (mut shadow, mut ao) = (0.0_f64, 0.0_f64);
        for b in &self.balls {
            let r = b.r / z;
            let rs = r * grow;
            let (dx, dy) = (x - b.at.0, y - b.at.1);
            let reach = (CLOSE * r + PENUMBRA.1 * rs).max(BALL_AO.2 * r);
            if dx.abs() > reach || dy.abs() > reach {
                continue;
            }
            // the shadow's centre, from the ball's middle: away from the key, held close
            let (ax, ay) = (b.at.0 - kx, b.at.1 - ky);
            let dk = (ax * ax + ay * ay).sqrt();
            let (sx, sy) = if dk > 1e-9 {
                let off = (dk * throw).min(CLOSE * r);
                (dx - ax / dk * off, dy - ay / dk * off)
            } else {
                (dx, dy)
            };
            let s = 1.0 - ss(PENUMBRA.0 * rs, PENUMBRA.1 * rs, (sx * sx + sy * sy).sqrt());
            let o = BALL_AO.0 * (1.0 - ss(BALL_AO.1 * r, BALL_AO.2 * r, (dx * dx + dy * dy).sqrt())) * deep;
            (shadow, ao) = (shadow.max(s), ao.max(o));
        }
        (shadow, ao)
    }

    /// The raised ink at the page point (`x`, `y`), its colour before light `alb`, the relief's fields `f` holding it:
    /// standing at its height, its normal leaning down its slope (the bevel), lit in the balls' shade (their occlusion
    /// a share [`INK_AO`] as deep), with the key's gloss as the eye sees it and each side light's coloured rim.
    fn ink(&self, f: &Fields, x: f64, y: f64, alb: [f64; 3]) -> [f64; 3] {
        let m = &self.mood;
        let z = NOTE_H * f.height(x, y).max(LOW);
        let gx = (f.height(x + SLOPE, y) - f.height(x - SLOPE, y)) / (2.0 * SLOPE);
        let gy = (f.height(x, y + SLOPE) - f.height(x, y - SLOPE)) / (2.0 * SLOPE);
        let n = norm3([-BEVEL_K * gx, -BEVEL_K * gy, 1.0]);
        let q = [x, y, z];
        let (shadow, ao) = self.ball_shade(x, y, z);
        let (light, l, open) = self.light(q, n, shadow, INK_AO * ao);
        let mut col: [f64; 3] = std::array::from_fn(|c| alb[c] * light[c]);
        // the key's gloss: sharp where the bevel tilts toward the half vector, a pin and a glaze over all
        let e = norm3(sub3(self.eye, q));
        let nh = dot3(n, norm3([l[0] + e[0], l[1] + e[1], l[2] + e[2]])).max(0.0);
        let tilt = ss(TILT.0, TILT.1, 1.0 - n[2]);
        let [(p0, k0), (p1, k1), (p2, k2)] = GLOSS;
        let gloss = (ipow(nh, p0) * k0 * tilt + ipow(nh, p1) * k1 + ipow(nh, p2) * k2) * open;
        for (o, k) in col.iter_mut().zip(m.key) {
            *o += 255.0 * k * gloss;
        }
        // each side light's rim
        for (at, rgb) in &self.sides {
            let ls = norm3(sub3(*at, q));
            let hs = norm3([ls[0], ls[1], ls[2] + 1.0]);
            let (sx, sy) = (at[0] - x, at[1] - y);
            let r = (sx * sx + sy * sy).sqrt() / m.side_r;
            let s = ipow(dot3(n, hs).max(0.0), RIM.0) * RIM.1 * m.side_k / (1.0 + r * r);
            for (o, c) in col.iter_mut().zip(rgb) {
                *o += 255.0 * c * s;
            }
        }
        col
    }

    /// The lacquered desk at the page point (`x`, `y`), round the page: wood grain in the mood's desk colour, the
    /// page's soft drop shadow away from the key and the balls' shadows, the key's soft highlight and the side lights'
    /// coloured sheen.
    fn desk(&self, x: f64, y: f64) -> [f64; 3] {
        let m = &self.mood;
        // the grain: long streaks across, slow waves in them
        let warp = 6.0 * vnoise(x * 0.004, y * 0.02, 3);
        let g = 0.55 * vnoise(x * 0.0035 + warp, y * 0.11, 5)
            + 0.3 * vnoise(x * 0.01, y * 0.35 + warp, 9)
            + 0.15 * vnoise(x * 0.05, y * 0.9, 11);
        let alb = m.desk.map(|c| c * (0.62 + 0.62 * g));
        // the page's drop shadow: the page moved away from the key
        let (dx, dy) = (x - self.key[0], y - self.key[1]);
        let dk = (dx * dx + dy * dy).sqrt().max(1e-6);
        let (off, fade, dark) = DROP;
        let (qx, qy) = (x - dx / dk * off, y - dy / dk * off);
        let (ox, oy) = ((-qx).max(qx - PAGE_W).max(0.0), (-qy).max(qy - PAGE_H).max(0.0));
        let sh = dark * (1.0 - ss(0.0, fade, (ox * ox + oy * oy).sqrt()));
        let q = [x, y, DESK_Z];
        let (ball, _) = self.ball_shade(x, y, DESK_Z);
        let (light, l, open) = self.light(q, [0.0, 0.0, 1.0], sh.max(ball), sh * 0.6);
        let mut col: [f64; 3] = std::array::from_fn(|c| alb[c] * light[c]);
        // the lacquer: the key's soft highlight, seen from straight above
        let nh = norm3([l[0], l[1], l[2] + 1.0])[2].max(0.0);
        let spec = (ipow(nh, 90) * 0.9 + ipow(nh, 9) * 0.10) * open;
        for (o, k) in col.iter_mut().zip(m.key) {
            *o += 255.0 * k * spec;
        }
        // the side lights' coloured sheen, out of the page's shadow
        for (at, rgb) in &self.sides {
            let ls = norm3(sub3(*at, q));
            let hs = norm3([ls[0], ls[1], ls[2] + 1.0])[2].max(0.0);
            let (sx, sy) = (at[0] - x, at[1] - y);
            let r = (sx * sx + sy * sy).sqrt() / m.side_r;
            let s = ipow(hs, 14) * 0.7 * m.side_k / (1.0 + r * r) * (1.0 - sh);
            for (o, c) in col.iter_mut().zip(rgb) {
                *o += 255.0 * c * s;
            }
        }
        col
    }
}

/// A frame's page before light ([`Unlit::new`]): the paper's colours, the ink's singe and the cover's relief.
pub(crate) struct Unlit<'a> {
    /// The paper's colours before light, a screen pixel each: the bare page, the bites' scorch and torn rims on it, and
    /// the specials' marks.
    paper: Rgb8,
    /// What the page's steps left: the ink's singe.
    page: Settled<'a>,
    /// The cover's relief over the page the frame reads.
    fields: Fields,
}

impl<'a> Unlit<'a> {
    /// The page of the world `w` before light: the bare page through its camera ([`super::paper::Paper::bare_view`]),
    /// scorched and torn where the bites reached ([`Settled::scorch`]), with the specials' marks on it if `marks`
    /// ([`specials::marks`]), and the cover's relief at the frame's time over the page it reads ([`World::seen`]).
    fn new(w: &World<'a>, marks: bool) -> Unlit<'a> {
        let d = w.d;
        let mut paper = d.pic.paper.bare_view(d.view);
        let page = d.pic.scene.page.settled(d);
        page.scorch(&mut paper);
        if marks {
            specials::marks(&mut paper, d, &page);
        }
        Unlit {
            paper,
            page,
            fields: d.pic.scene.relief.at(d.p, w.seen()),
        }
    }

    /// The ink's colour before light at the screen pixel (`sx`, `sy`): [`INK_ALB`], singed as far as the bites singed
    /// it there.
    fn ink(&self, sx: usize, sy: usize) -> [f64; 3] {
        let k = self.page.singe(sx, sy);
        std::array::from_fn(|c| INK_ALB[c] + (SINGED_INK[c] - INK_ALB[c]) * k)
    }

    /// What lies at the page point (`x`, `y`): the desk (0), the paper (1) or the ink (2).
    fn under(&self, x: f64, y: f64) -> u8 {
        if !on_page(x, y) {
            0
        } else if self.fields.ink(x, y) {
            2
        } else {
            1
        }
    }

    /// Its colours before light through the camera `view`: at each pixel's middle the ink where the relief holds ink,
    /// and the paper elsewhere.
    #[cfg(test)]
    fn albedo(mut self, view: (f64, f64, f64)) -> Rgb8 {
        for sy in 0..H {
            for sx in 0..W {
                let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
                if self.under(x, y) == 2 {
                    let ink = self.ink(sx, sy).map(|c| (c + 0.5).clamp(0.0, 255.0) as u8);
                    self.paper.px_mut(sx, sy).copy_from_slice(&ink);
                }
            }
        }
        self.paper
    }
}

/// The page's colours before light through the frame's camera: the bare page, the bites scorched into it, the
/// specials' marks, and the ink ([`INK_ALB`], singed near the bites) where the cover's relief stands at each pixel's
/// middle ([`Unlit`]). (The lit page lights them where it samples them; the tests read them here.)
#[cfg(test)]
pub(crate) fn albedo_view(w: &World) -> Rgb8 {
    Unlit::new(w, true).albedo(w.d.view)
}

/// [`albedo_view`] without the specials' marks.
#[cfg(test)]
pub(crate) fn unmarked_view(w: &World) -> Rgb8 {
    Unlit::new(w, false).albedo(w.d.view)
}

/// Whether the page point (`x`, `y`) lies on the page.
fn on_page(x: f64, y: f64) -> bool {
    (0.0..PAGE_W).contains(&x) && (0.0..PAGE_H).contains(&y)
}

/// Today's layers, drawn over the lit page as they are drawn today, and the balls they show: the balls with their
/// rests, pops and states; each turn still on the page's target ring, sights and shots; and the dark of a lights-out.
pub(crate) fn today(img: &mut Rgb8, d: &Draw) -> Vec<ShownBall> {
    let shown = balls::draw(img, d);
    for k in d.turns() {
        balls::ring(img, d, k);
        specials::sights(img, d, k);
        shots::fly(img, d, k);
    }
    specials::dark(img, d);
    shown
}

/// The frame of the world `w`, 360 x 640, in the kit's order, and the balls it shows: the backdrop, today's layers
/// over it, what is drawn over the world in light, the glows (each times the mood's `glow_k`), the clip, Boxing's bloom
/// and grade, the mood's vignette with the top scrim, and the bytes (`np.clip(img, 0, 255).astype(np.uint8)`). The
/// banner and the screen go on after it.
pub(crate) fn render(w: &World) -> (Rgb8, Vec<ShownBall>) {
    let mut arr: Img<f32> = Img::new(W, H, 3);
    w.backdrop(&mut arr);
    // the lit page holds whole steps of 5: its bytes are exact
    let mut img: Rgb8 = Img::from_vec(W, H, 3, arr.data.iter().map(|&v| np::clip_u8_f32(v)).collect());
    let shown = today(&mut img, w.d);
    let mut arr: Img<f32> = Img::from_vec(W, H, 3, img.data.iter().map(|&v| f32::from(v)).collect());
    w.over_world(&mut arr);
    let mut glows = Vec::new();
    w.glows(&mut glows);
    for g in &mut glows {
        g.inten *= w.mood.glow_k;
    }
    let mut img: Img<f64> = Img::from_vec(W, H, 3, arr.data.iter().map(|&v| f64::from(v)).collect());
    raster::apply_glows(&mut img, &glows);
    for v in &mut img.data {
        *v = np::clip(*v, 0.0, 255.0);
    }
    let img = post::bloom(&img, BLOOM.0, BLOOM.1, None);
    let mut img = post::grade(&img, GRADE.0, GRADE.1, 0.0, 1.0);
    let (vig, scrim) = (
        post::vignette(w.mood.vig, VIGNETTE.0, VIGNETTE.1, VIGNETTE.2),
        post::top_scrim(SCRIM.0, SCRIM.1, SCRIM.2),
    );
    for (i, c) in img.data.iter_mut().enumerate() {
        *c = np::clip(*c * vig.data[i / 3] * scrim.data[i / 3], 0.0, 255.0);
    }
    let img = Img::from_vec(W, H, 3, img.data.iter().map(|&v| np::clip_u8(v)).collect());
    (img, shown)
}

/// The paper's normal at the page point (`x`, `y`): straight up, but leaning out over the page's outer edge.
fn bevel(x: f64, y: f64) -> [f64; 3] {
    let (width, lean) = BEVEL;
    let edge = x.min(y).min(PAGE_W - x).min(PAGE_H - y);
    if edge >= width {
        return [0.0, 0.0, 1.0];
    }
    let out = if edge == x {
        [-1.0, 0.0]
    } else if edge == y {
        [0.0, -1.0]
    } else if edge == PAGE_W - x {
        [1.0, 0.0]
    } else {
        [0.0, 1.0]
    };
    norm3([out[0] * lean, out[1] * lean, 1.0])
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `v` scaled to length 1 (a zero vector stays near zero).
fn norm3(v: [f64; 3]) -> [f64; 3] {
    let n = dot3(v, v).sqrt().max(1e-9);
    [v[0] / n, v[1] / n, v[2] / n]
}

/// `x` to the whole power `n`, by squaring: the same bits on every PC.
fn ipow(mut x: f64, mut n: u32) -> f64 {
    let mut out = 1.0;
    while n > 0 {
        if n & 1 == 1 {
            out *= x;
        }
        x *= x;
        n >>= 1;
    }
    out
}

/// A hash of the lattice point (`i`, `j`) and `seed` to 0..1.
pub(super) fn hash2(i: i64, j: i64, seed: u64) -> f64 {
    let mut h = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (j as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ seed;
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 29;
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// Smooth value noise at (`x`, `y`) from `seed`, 0..1: the lattice's four values round the point, mixed smoothly.
pub(super) fn vnoise(x: f64, y: f64, seed: u64) -> f64 {
    let (i, j) = (x.floor(), y.floor());
    let (fx, fy) = (x - i, y - j);
    let (ux, uy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (i, j) = (i as i64, j as i64);
    let (a, b) = (hash2(i, j, seed), hash2(i + 1, j, seed));
    let (c, d) = (hash2(i, j + 1, seed), hash2(i + 1, j + 1, seed));
    let top = a + (b - a) * ux;
    let bottom = c + (d - c) * ux;
    top + (bottom - top) * uy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_powers_are_repeated_products() {
        assert_eq!(ipow(0.5, 0), 1.0);
        assert_eq!(ipow(0.5, 1), 0.5);
        assert_eq!(ipow(0.5, 9), 1.0 / 512.0);
        assert_eq!(ipow(2.0, 14), 16384.0);
        let x = 0.987_f64;
        let mut by_hand = 1.0;
        for _ in 0..90 {
            by_hand *= x;
        }
        assert!((ipow(x, 90) - by_hand).abs() < 1e-12);
    }

    #[test]
    fn the_bevel_leans_out_at_the_edge_only() {
        assert_eq!(bevel(360.0, 320.0), [0.0, 0.0, 1.0]);
        assert_eq!(bevel(1.4, 320.0), [0.0, 0.0, 1.0]);
        let left = bevel(0.5, 320.0);
        assert!(left[0] < -0.6 && left[1] == 0.0 && left[2] > 0.7);
        let bottom = bevel(360.0, PAGE_H - 0.2);
        assert!(bottom[1] > 0.6 && bottom[0] == 0.0);
        assert!((dot3(left, left) - 1.0).abs() < 1e-12);
    }

    #[test]
    fn value_noise_is_smooth_and_in_range() {
        for k in 0..2000 {
            let (x, y) = (f64::from(k) * 0.37 - 300.0, f64::from(k) * 0.11 - 50.0);
            let v = vnoise(x, y, 5);
            assert!((0.0..=1.0).contains(&v), "({x}, {y}): {v}");
            assert!((vnoise(x + 1e-6, y, 5) - v).abs() < 1e-4, "({x}, {y})");
        }
        assert_eq!(vnoise(3.0, 4.0, 9), hash2(3, 4, 9));
    }
}
