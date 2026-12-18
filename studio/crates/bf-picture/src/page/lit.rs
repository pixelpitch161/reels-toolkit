//! The lit page (the Bar Fight look plan; look spike 2): one frame's world and the light it is drawn in.
//!
//! A frame's [`World`] holds its mood's light worked out for the camera: the key's pool aimed between the page's
//! middle and the camera's ([`Mood::follow`]), the key hanging off the pool's aim, a light in each side's colour
//! beyond each long edge of the page, the eye over the view's middle and the frame's emitters (point lights on or
//! over the page). Its stages mirror the kit's hooks:
//!
//! - [`World::backdrop`]: the lit page pass, the page and the desk round it lit per pixel and dithered in steps of 5
//!   as Boxing's canvas is. The paper's colours before light are the flat page's: printed, bitten and scorched, marked
//!   and written on ([`albedo_view`]); its edge is bevelled; a fresh bite's ember adds its light on its rim
//!   ([`World::embers`]). The desk lies a little under the paper, lacquered wood with the page's soft drop shadow on it
//!   and the lights' sheen.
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
//! and a pixel is its colour before light times its light, plus what it emits. Space is the page's: x across and y
//! down in page units, z up from the paper.

use bf_barfight::page::{PAGE_H, PAGE_W};

use super::bites::{self, EMBER_S};
use super::camera::to_page;
use super::{Draw, Mood, balls, shots, specials};
use crate::config::{BAYER, H, W, lerp, ss};
use crate::img::{Img, Rgb8};
use crate::raster::{self, Glow};
use crate::{np, post};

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
    /// The eye, over the view's middle, for the highlights.
    #[expect(
        dead_code,
        reason = "nothing on the page is glossy yet: the ink's gloss will look from it"
    )]
    pub eye: [f64; 3],
    /// The point lights on or over the page.
    pub emitters: Vec<Emitter>,
}

impl<'a> World<'a> {
    /// The world of the frame `d`, at the video's time `card_t` for the cards' parts (`None` for the page alone): the
    /// picture's mood worked out for the frame's camera, and no emitters.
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
        }
    }

    /// The lit page pass into `arr` (360 x 640 RGB, 0 to 255 a channel before the clip): at each pixel's middle, the
    /// page lit with the fresh bites' embers on it, or the desk where the page does not reach, dithered in steps of 5.
    pub(crate) fn backdrop(&self, arr: &mut Img<f32>) {
        let albedo = albedo_view(self);
        let embers = self.embers();
        let view = self.d.view;
        for sy in 0..H {
            for sx in 0..W {
                let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
                let col = if (0.0..PAGE_W).contains(&x) && (0.0..PAGE_H).contains(&y) {
                    let a = albedo.px(sx, sy);
                    let mut col = self.paper(x, y, [a[0], a[1], a[2]].map(f64::from));
                    if let Some(embers) = &embers {
                        for (c, e) in col.iter_mut().zip(embers[sy * W + sx]) {
                            *c += e;
                        }
                    }
                    col
                } else {
                    self.desk(x, y)
                };
                let bayer = BAYER[sy % 4][sx % 4];
                for (o, c) in arr.px_mut(sx, sy).iter_mut().zip(col) {
                    *o = np::floor_dither_step(c, STEP, bayer) as f32;
                }
            }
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

    /// The paper at the page point (`x`, `y`), its colour before light `alb`: lit, its edge bevelled.
    fn paper(&self, x: f64, y: f64, alb: [f64; 3]) -> [f64; 3] {
        let (light, _, _) = self.light([x, y, 0.0], bevel(x, y), 0.0, 0.0);
        std::array::from_fn(|c| alb[c] * light[c])
    }

    /// The lacquered desk at the page point (`x`, `y`), round the page: wood grain in the mood's desk colour, the
    /// page's soft drop shadow away from the key, the key's soft highlight and the side lights' coloured sheen.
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
        let (light, l, open) = self.light(q, [0.0, 0.0, 1.0], sh, sh * 0.6);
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

/// The page's colours before light through the frame's camera: the paper as printed, the bites scorched into it and the
/// cover written on it, the specials' marks, and the cover being written now, drawn as the flat page draws them.
pub(crate) fn albedo_view(w: &World) -> Rgb8 {
    let d = w.d;
    let mut img = d.pic.paper.view(d.view);
    let page = d.pic.scene.page.settle(&mut img, d);
    specials::marks(&mut img, d, &page);
    page.ink(&mut img, d);
    img
}

/// Today's layers, drawn over the lit page as they are drawn today: the balls with their rests, pops and states; each
/// turn still on the page's target ring, sights and shots; and the dark of a lights-out.
pub(crate) fn today(img: &mut Rgb8, d: &Draw) {
    balls::draw(img, d);
    for k in d.turns() {
        balls::ring(img, d, k);
        specials::sights(img, d, k);
        shots::fly(img, d, k);
    }
    specials::dark(img, d);
}

/// The frame of the world `w`, 360 x 640, in the kit's order: the backdrop, today's layers over it, what is drawn
/// over the world in light, the glows (each times the mood's `glow_k`), the clip, Boxing's bloom and grade, the mood's
/// vignette with the top scrim, and the bytes (`np.clip(img, 0, 255).astype(np.uint8)`). The banner and the screen go
/// on after it.
pub(crate) fn render(w: &World) -> Rgb8 {
    let mut arr: Img<f32> = Img::new(W, H, 3);
    w.backdrop(&mut arr);
    // the lit page holds whole steps of 5: its bytes are exact
    let mut img: Rgb8 = Img::from_vec(W, H, 3, arr.data.iter().map(|&v| np::clip_u8_f32(v)).collect());
    today(&mut img, w.d);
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
    Img::from_vec(W, H, 3, img.data.iter().map(|&v| np::clip_u8(v)).collect())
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
