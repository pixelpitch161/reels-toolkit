//! The lit page (the Bar Fight look plan; look spike 2): one frame's world and the light it is drawn in.
//!
//! A frame's [`World`] holds its mood's light worked out for the camera: the key's pool aimed between the page's
//! middle and the camera's ([`Mood::follow`]), the key hanging off the pool's aim, a light in each side's colour
//! beyond each long edge of the page, the eye over the view's middle, how dark a lights-out has the room
//! ([`World::dim`]: the ambient, the key and the side lights are [`lamp`] as strong), and the frame's own lights: its
//! emitters (point lights over the page: a shooting ball, each fresh hit, the specials' sights, the K.O.), its shots'
//! heads' lights and the glows the page files (each head's, along each trail, each fresh hit's, each aim ring's, the
//! sights', the K.O.'s). [`World::new`] gathers those and makes each as strong as the mood's [`Mood::glow_k`] says, the
//! one place it is applied. Its stages mirror the kit's hooks:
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
//!   ([`World::ball_shade`]), on the paper, the ink and the desk, and on the line-up card's sheet while the card shows.
//! - [`World::over_world`]: what is drawn over the page and the balls, its light added, what is solid of it mixed in:
//!   each turn's special's sight ([`specials::sights`]), what the balls wear ([`balls::states`]), then each turn's
//!   target ring ([`balls::ring`]), the shots its special drops ([`specials::drops`]), its other shots and its hits'
//!   sparks ([`super::shots::fly`]).
//! - [`World::glows`]: the glows the page files.
//!
//! The kit runs the stages as its hooks ([`super::world`]): the backdrop under the glass balls it draws, what lives on
//! the page over them, `over_world`, the glows, then Boxing's bloom, grade, vignette (the mood's) and top scrim. The
//! popped balls' glass ([`World::glass`], [`shatter`]) goes between them: what lies on the page over the backdrop, what
//! flies over the balls under `over_world`, and a ball cracked but still whole over it.
//!
//! A side's colour drawn as light or as words is [`lifted`] first: raised to luma 110 at the least, its hue kept, so a
//! near-black side still shoots light.
//!
//! The light at a surface point `q` facing `n`, with its shadow and ambient occlusion (`ao`):
//!
//! ```text
//! pool  = spill + (1 - spill)(1 - smoothstep(pool.0, pool.1, |(x, y) - aim|))
//! room  = 1 - 0.75 dim
//! light = room (amb (1 - ao) + key max(n.l, 0) pool (1 - 0.85 shadow)
//!         + each side: rgb max(n.v / |v|, 0) / (1 + (|v| / side_r)^2) side_k (1 - 0.4 ao))
//!       + each emitter: rgb (0.3 + 0.7 max(n.v / |v|, 0)) / (1 + (|v| / r)^2)
//!       + each head's light: the same
//! ```
//!
//! and a pixel is its colour before light times its light, plus what it emits; on the paper the heads' share is eased
//! off as the paper nears luma [`BURN`] ([`eased`]), so a head never burns the paper it lights white. The ink
//! stands at `NOTE_H height` (half its height at least, for its light), its normal `(-BEVEL_K gx, -BEVEL_K gy, 1)`
//! normalised from its height's slope over half a unit, and adds its gloss and the side lights' rims, `h` the half
//! vector between the key's direction and the eye's:
//!
//! ```text
//! gloss = 255 room key (max(n.h, 0)^50 1.25 tilt + max(n.h, 0)^400 0.55 + max(n.h, 0)^8 0.025) pool (1 - 0.85 shadow),
//!         tilt = smoothstep(0.02, 0.22, 1 - n.z)
//! rim   = each side: 255 room rgb max(n.h_side, 0)^18 0.9 side_k / (1 + (d / side_r)^2)
//! ```
//!
//! with `h_side` the half vector between the side light's direction and straight up, `d` how far off it lies across
//! the page. On the paper a note's shadow is its soft copy looked up `0.8 NOTE_H d_key / key_z` toward the key,
//! `clamp((soft - 0.08) 1.7, 0, 1)`, and its ambient occlusion `0.55 soft` there. Space is the page's: x across and y
//! down in page units, z up from the paper.

use bf_barfight::page::{PAGE_H, PAGE_W};
use bf_core::dmath;

use super::balls::{self, PageBall};
use super::bites::{self, EMBER_S, SINGED_INK};
use super::camera::to_page;
use super::relief::{BEVEL_K, Fields, INK_ALB, NOTE_H};
use super::shots::{self, Settled};
use super::strike::{self, Struck};
use super::{Draw, Mood, shatter, specials};
use crate::config::{BAYER, H, W, lerp, ss};
use crate::img::{Img, Rgb8};
use crate::np;
use crate::post;
use crate::raster::Glow;

/// A ball's middle over the paper: the balls float, their bottoms clear of the raised ink. The frame's emitters hang
/// at this height too.
pub(crate) const HB: f64 = 38.0;
/// The least luma a side's colour is drawn at as light or as words ([`lifted`]).
const LIFT: f64 = 110.0;
/// The luma the shots' heads' light lifts the paper toward and never past ([`eased`]): about the paper's under the
/// desk lamp, below look spike 2's "exposure must keep paper under about 225, or it burns", so a head's glyph and
/// halo keep room to read over the paper it lights.
pub(crate) const BURN: f64 = 205.0;
/// How far a ball's shadow may fall from under it at the most, a share of the ball's drawn radius (the owner's "stay
/// pretty close to the fighters"), and where its penumbra starts and ends, shares of the shadow's own radius.
pub(super) const CLOSE: f64 = 0.3;
const PENUMBRA: (f64, f64) = (0.45, 1.3);
/// How much farther out the shadow of a ball lies that a show lifts, a share of its radius for each radius it is lifted.
const LIFTED: f64 = 0.2;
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
/// How much of the room's light a lights-out takes at its darkest ([`lamp`]), and how much of the light on the glass
/// balls and on what stands on them ([`glass_lamp`]): less, so the fighters still read in the dark.
const DIM: f64 = 0.75;
const GLASS_DIM: f64 = 0.5;
/// How much wider the key's pool is while the line-up card's sheet shows, its first radius and its second, so the
/// sheet is lit from edge to edge.
const CARD_POOL: (f64, f64) = (2.0, 1.6);
/// The eye's height over the view's middle.
const EYE_Z: f64 = 1400.0;
/// A side light's strength over its colour's largest channel (Boxing's corner lights).
const SIDE_GAIN: f64 = 1.1;
/// The lit page's steps: Boxing's canvas is dithered in steps of 5.
pub(super) const STEP: f64 = 5.0;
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
/// The kit's grade (its post chain's `post::grade(0.18, 1.18, 0.0, 1.0)`: contrast, saturation, black point, gamma),
/// for the mini-map's page, which is lit on the finished frame ([`flat_view`]).
const GRADE: (f64, f64, f64, f64) = (0.18, 1.18, 0.0, 1.0);

/// A point light on or over the page: its page point and height, its light (a multiplier a channel) and its reach
/// in page units. A frame's emitters are as strong as its mood's `glow_k` makes them ([`World::new`] applies it).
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
    /// The video's time, for the cards' parts of the world (the line-up card's sheet and balls); `None` for the page
    /// alone.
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
    /// The point lights over the page: a shooting ball's, each fresh hit's, the K.O.'s ([`World::new`]).
    pub emitters: Vec<Emitter>,
    /// Each shot's head's light over the page ([`World::new`]): point lights too, eased on the paper ([`eased`]).
    pub heads: Vec<Emitter>,
    /// The glows the page files: each shot's head's and along its trail, each fresh hit's flash, each aim ring's, the
    /// K.O.'s ([`World::new`]).
    glows: Vec<Glow>,
    /// The balls standing on the page, floating at [`HB`] and casting their shadows on it ([`balls::on_page`]).
    pub balls: Vec<PageBall>,
    /// The popped balls' glass, flying or lying on the page, the lowest piece first ([`shatter::glass`]).
    pub glass: Vec<shatter::Glass>,
    /// How dark a lights-out has the room, 0 to 1 ([`specials::dim`]): the ambient, the key and the side lights are
    /// [`lamp`] of it as strong, on the page, the ink and the desk, their gloss and sheen too.
    pub dim: f64,
    /// How much of the line-up card's sheet shows, 0 (as for the page alone) to 1 ([`super::cards::Times::sheet`]).
    /// The card covers the match: as much of it as shows, so much weaker are the match's lights and a lights-out's
    /// dark, and so much wider the key's pool ([`CARD_POOL`]).
    pub sheet: f64,
    /// The line-up card's balls, standing on it or flying to or from the page ([`Cards::balls`](super::cards::Cards)):
    /// they cast their shadows as the page's balls do.
    pub card: Vec<PageBall>,
    /// What the fighters' shows draw in the frame ([`super::strike`]): nothing for fighters without one.
    pub struck: Struck,
}

impl<'a> World<'a> {
    /// The world of the frame `d`, at the video's time `card_t` for the cards' parts (`None` for the page alone): the
    /// picture's mood worked out for the frame's camera, a lights-out's dark ([`specials::dim`]), the balls standing
    /// on the page and on the line-up card, and the frame's own lights ([`lights`]), each emitter's and each head's
    /// light and each glow's strength times the mood's `glow_k`: the one place it is applied. The lights and the dark
    /// are the match's, so they go as the line-up card's sheet comes over it.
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
        let struck = strike::gather(d, card_t.unwrap_or(d.p), (key[0], key[1]));
        let balls = balls::posed(balls::on_page(d), &struck);
        let screen = &d.pic.screen;
        let sheet = card_t.map_or(0.0, |t| screen.times.sheet(t));
        let card = card_t.map_or_else(Vec::new, |t| screen.cards.balls(d.pic, t, d.view));
        let dim = specials::dim(d, &struck.turns).max(struck.dim) * (1.0 - sheet);
        let (mut emitters, mut heads, mut glows) = lights(d, &balls, dim, &struck);
        let shine = mood.glow_k * (1.0 - sheet);
        for e in emitters.iter_mut().chain(&mut heads) {
            e.rgb = e.rgb.map(|c| c * shine);
        }
        for g in &mut glows {
            g.inten *= shine;
        }
        struck.glows(shine, &mut glows);
        World {
            d,
            card_t,
            mood,
            aim,
            key,
            sides,
            eye: [cx, cy, EYE_Z],
            emitters,
            heads,
            glows,
            balls,
            glass: shatter::glass(d),
            dim,
            sheet,
            card,
            struck,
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
        let (mx, my) = to_page(view, W as f64 / 2.0, H as f64 / 2.0);
        let swells = self.struck.swells(norm3(sub3(self.key, [mx, my, 0.0])));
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
                // where a strike's swell runs under the paper, what shows here is printed a little way off
                let swell = swells.as_ref().and_then(|s| {
                    let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
                    s.at(x, y).filter(|_| on_page(x, y))
                });
                let (bx, by) = swell.map_or((0.0, 0.0), |s| s.by);
                let (px, py) = match swell {
                    Some(_) => (moved(sx, bx * view.2, W), moved(sy, by * view.2, H)),
                    None => (sx, sy),
                };
                let a = unlit.paper.px(px, py);
                let (paper, ink) = ([a[0], a[1], a[2]].map(f64::from), unlit.ink(px, py));
                let split = corners.as_ref().is_some_and(|under| {
                    let at = |i: usize, j: usize| under[j * (W + 1) + i];
                    let k = at(px, py);
                    at(px + 1, py) != k || at(px, py + 1) != k || at(px + 1, py + 1) != k
                });
                let mut col = if split {
                    let mut sum = [0.0; 3];
                    for (fx, fy) in QUARTERS {
                        let (x, y) = to_page(view, sx as f64 + fx, sy as f64 + fy);
                        for (s, c) in sum
                            .iter_mut()
                            .zip(self.sample(&unlit.fields, x + bx, y + by, paper, ink))
                        {
                            *s += c;
                        }
                    }
                    sum.map(|s| s * 0.25)
                } else {
                    let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
                    self.sample(&unlit.fields, x + bx, y + by, paper, ink)
                };
                if let Some(s) = swell {
                    col = if s.gone {
                        strike::DESK
                    } else {
                        col.map(|c| c * s.lit + s.glint)
                    };
                }
                let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
                if self.struck.light.is_some() {
                    col = self.struck.shone(sx, sy, col, unlit.under(x + bx, y + by) == 2);
                }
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

    /// What is drawn over the page and the balls, into `arr` (0 to 255 a channel before the clip): its light is added,
    /// what is solid of it (a dome's glass, ice, a cover's fog, a charge's glyph, a big shot) mixed in over what lies
    /// there. It is each turn still on the page's special's sight ([`specials::sights`]), what each ball standing on
    /// the page, or flying back to the line-up card, wears ([`balls::states`]), then each turn's target ring
    /// ([`balls::ring`]), the shots its special drops ([`specials::drops`]), its other shots and its hits' sparks
    /// ([`shots::fly`]): a shot in the air is nearer the camera than the balls and their domes.
    pub(crate) fn over_world(&self, arr: &mut Img<f32>) {
        let d = self.d;
        let old = |k: &usize| !self.struck.draws(*k);
        for k in d.turns().filter(old) {
            specials::sights(arr, self, k);
        }
        balls::states(arr, self, &self.balls);
        balls::states(arr, self, &self.card);
        for k in d.turns() {
            if !self.struck.unringed.contains(&k) {
                balls::ring(arr, d, k);
            }
            if old(&k) {
                specials::drops(arr, self, k);
            }
            shots::fly(arr, d, k, &self.struck);
        }
    }

    /// The glows the page files, added to `out` as [`World::new`] made them (the mood's `glow_k` already in them).
    pub(crate) fn glows(&self, out: &mut Vec<Glow>) {
        out.extend_from_slice(&self.glows);
    }

    /// How much of the key reaches the page point (`x`, `y`): all of it within the pool's first radius round its aim,
    /// falling to the spill's share from its second out; the pool as much wider as the line-up card's sheet shows
    /// ([`CARD_POOL`]).
    fn pool(&self, x: f64, y: f64) -> f64 {
        let (dx, dy) = (x - self.aim.0, y - self.aim.1);
        let m = &self.mood;
        let near = m.pool.0 * lerp(1.0, CARD_POOL.0, self.sheet);
        let far = m.pool.1 * lerp(1.0, CARD_POOL.1, self.sheet);
        m.spill + (1.0 - m.spill) * (1.0 - ss(near, far, (dx * dx + dy * dy).sqrt()))
    }

    /// The light on the surface point `q` facing `n` (a unit normal), with its `shadow` from the key and its ambient
    /// occlusion `ao` (each 0 to 1): the room's ([`World::room`], as strong as a lights-out leaves it) and the
    /// emitters', and the shots' heads', each a multiplier a channel; with the key's direction from `q` and how much of
    /// the key is open to it (its pool, less its shadow).
    pub(super) fn light(&self, q: [f64; 3], n: [f64; 3], shadow: f64, ao: f64) -> ([f64; 3], [f64; 3], [f64; 3], f64) {
        let (mut light, l, open) = self.room(q, n, shadow, ao, lamp(self.dim));
        for e in &self.emitters {
            let w = reach(e, q, n);
            for (o, c) in light.iter_mut().zip(e.rgb) {
                *o += c * w;
            }
        }
        let mut heads = [0.0; 3];
        for e in &self.heads {
            let w = reach(e, q, n);
            for (o, c) in heads.iter_mut().zip(e.rgb) {
                *o += c * w;
            }
        }
        (self.struck.lit(q, n, light), heads, l, open)
    }

    /// How dark the shadows of what the shows have in the air are on the page at the page point (`x`, `y`), 0 to 1.
    fn shaded(&self, x: f64, y: f64) -> f64 {
        if self.struck.shade.is_none() {
            return 0.0;
        }
        self.struck.shaded(self.d.at(x, y))
    }

    /// The room's light on the surface point `q` facing `n` (a unit normal), with its `shadow` from the key and its
    /// ambient occlusion `ao` (each 0 to 1), `room` as strong: the ambient, the key and the side lights, a multiplier a
    /// channel; with the key's direction from `q` and how much of the key is open to it (its pool, less its shadow).
    pub(super) fn room(&self, q: [f64; 3], n: [f64; 3], shadow: f64, ao: f64, room: f64) -> ([f64; 3], [f64; 3], f64) {
        let m = &self.mood;
        let l = norm3(sub3(self.key, q));
        let open = self.pool(q[0], q[1]) * (1.0 - SHADE.0 * shadow);
        let lit = dot3(n, l).max(0.0) * open;
        let mut light: [f64; 3] = std::array::from_fn(|c| room * (m.amb[c] * (1.0 - ao) + m.key[c] * lit));
        for (at, rgb) in &self.sides {
            let v = sub3(*at, q);
            let d = dot3(v, v).sqrt().max(1e-6);
            let r = d / m.side_r;
            let w = room * (dot3(n, v) / d).max(0.0) / (1.0 + r * r) * m.side_k * (1.0 - SHADE.1 * ao);
            for (o, c) in light.iter_mut().zip(rgb) {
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
        let shadow = shadow.max(ball).max(self.shaded(x, y));
        let (light, heads, _, _) = self.light([x, y, 0.0], bevel(x, y), shadow, ao);
        eased(alb, light, heads)
    }

    /// The floating balls' shade at the page point (`x`, `y`) at the height `h` (the paper, the raised ink, the desk,
    /// the line-up card's sheet or a piece of glass), the page's balls and the card's together: the darkest of their
    /// shadows from the key, and of their ambient occlusions, each 0 to 1; none higher than their middles (`h > HB`),
    /// where the key shines past them. A ball's shadow is a soft disc a little wider than the ball, pushed away from
    /// the key as far as the ball's float throws it but never more than [`CLOSE`] of the ball's radius, so it stays
    /// under the ball ([`World::ball_throw`]); its occlusion is a soft halo round its middle, as deep as the point lies
    /// under the ball. `R` is the ball's drawn radius in page units:
    ///
    /// ```text
    /// k = (HB - h) / (key_z - HB)      off = min(|ball - key_xy| k, CLOSE R)      rs = R (key_z - h) / (key_z - HB)
    /// centre = ball + unit(ball - key_xy) off      (no offset when the ball is under the key)
    /// shadow = 1 - smoothstep(0.45 rs, 1.3 rs, |p - centre|)
    /// ao     = 0.42 (1 - smoothstep(0.1 R, 1.9 R, |p - ball|)) (1 - h / HB)
    /// ```
    pub(super) fn ball_shade(&self, x: f64, y: f64, h: f64) -> (f64, f64) {
        if h > HB {
            return (0.0, 0.0);
        }
        let z = self.d.z();
        let span = (self.key[2] - HB).max(1e-6);
        let (grow, deep) = ((self.key[2] - h) / span, 1.0 - h / HB);
        let (mut shadow, mut ao) = (0.0_f64, 0.0_f64);
        for b in self.balls.iter().chain(&self.card) {
            let r = b.r / z;
            let rs = r * grow;
            let (dx, dy) = (x - b.at.0, y - b.at.1);
            let reach = (CLOSE * r + PENUMBRA.1 * rs).max(BALL_AO.2 * r) + LIFTED * b.lift * r;
            if dx.abs() > reach || dy.abs() > reach {
                continue;
            }
            let (ox, oy) = self.ball_throw(b.at, r, h);
            // (one a show lifts leaves its shadow farther behind, and it fades)
            let far = 1.0 + LIFTED * b.lift * r / dmath::hypot(ox, oy).max(1e-6);
            let (ox, oy, up) = if b.lift > 0.0 {
                (ox * far, oy * far, 1.0 / (1.0 + 0.3 * b.lift))
            } else {
                (ox, oy, 1.0)
            };
            let (sx, sy) = (dx - ox, dy - oy);
            let s = penumbra(rs, (sx * sx + sy * sy).sqrt()) * up;
            let o = BALL_AO.0 * (1.0 - ss(BALL_AO.1 * r, BALL_AO.2 * r, (dx * dx + dy * dy).sqrt())) * deep * up;
            (shadow, ao) = (shadow.max(s), ao.max(o));
        }
        (shadow, ao)
    }

    /// How far from under it the shadow of a ball of the radius `r` (page units) floating over the page point `at` lies at
    /// the height `h`: across the page away from the key, as far as its float throws it, held to [`CLOSE`] of its
    /// radius (nowhere when it is right under the key).
    pub(super) fn ball_throw(&self, at: (f64, f64), r: f64, h: f64) -> (f64, f64) {
        let [kx, ky, kz] = self.key;
        let (ax, ay) = (at.0 - kx, at.1 - ky);
        let dk = (ax * ax + ay * ay).sqrt();
        if dk > 1e-9 {
            let off = (dk * ((HB - h) / (kz - HB).max(1e-6))).min(CLOSE * r);
            (ax / dk * off, ay / dk * off)
        } else {
            (0.0, 0.0)
        }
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
        let (light, heads, l, open) = self.light(q, n, shadow.max(self.shaded(x, y)), INK_AO * ao);
        let mut col: [f64; 3] = std::array::from_fn(|c| alb[c] * (light[c] + heads[c]));
        // the key's gloss: sharp where the bevel tilts toward the half vector, a pin and a glaze over all
        let e = norm3(sub3(self.eye, q));
        let nh = dot3(n, norm3([l[0] + e[0], l[1] + e[1], l[2] + e[2]])).max(0.0);
        let tilt = ss(TILT.0, TILT.1, 1.0 - n[2]);
        let [(p0, k0), (p1, k1), (p2, k2)] = GLOSS;
        let room = lamp(self.dim);
        let gloss = (ipow(nh, p0) * k0 * tilt + ipow(nh, p1) * k1 + ipow(nh, p2) * k2) * open * room;
        for (o, k) in col.iter_mut().zip(m.key) {
            *o += 255.0 * k * gloss;
        }
        // each side light's rim
        for (at, rgb) in &self.sides {
            let ls = norm3(sub3(*at, q));
            let hs = norm3([ls[0], ls[1], ls[2] + 1.0]);
            let (sx, sy) = (at[0] - x, at[1] - y);
            let r = (sx * sx + sy * sy).sqrt() / m.side_r;
            let s = room * ipow(dot3(n, hs).max(0.0), RIM.0) * RIM.1 * m.side_k / (1.0 + r * r);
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
        let shadow = sh.max(ball).max(self.shaded(x, y));
        let (light, heads, l, open) = self.light(q, [0.0, 0.0, 1.0], shadow, sh * 0.6);
        let mut col: [f64; 3] = std::array::from_fn(|c| alb[c] * (light[c] + heads[c]));
        // the lacquer: the key's soft highlight, seen from straight above
        let room = lamp(self.dim);
        let nh = norm3([l[0], l[1], l[2] + 1.0])[2].max(0.0);
        let spec = (ipow(nh, 90) * 0.9 + ipow(nh, 9) * 0.10) * open * room;
        for (o, k) in col.iter_mut().zip(m.key) {
            *o += 255.0 * k * spec;
        }
        // the side lights' coloured sheen, out of the page's shadow
        for (at, rgb) in &self.sides {
            let ls = norm3(sub3(*at, q));
            let hs = norm3([ls[0], ls[1], ls[2] + 1.0])[2].max(0.0);
            let (sx, sy) = (at[0] - x, at[1] - y);
            let r = (sx * sx + sy * sy).sqrt() / m.side_r;
            let s = room * ipow(hs, 14) * 0.7 * m.side_k / (1.0 + r * r) * (1.0 - sh);
            for (o, c) in col.iter_mut().zip(rgb) {
                *o += 255.0 * c * s;
            }
        }
        col
    }
}

/// The frame `d`'s own lights at their own strength, before the mood's `glow_k`: its emitters, its shots' heads' lights
/// and its glows. The shooters' emitters (of the balls standing on the page, `standing`, in a lights-out's dark `dim`,
/// [`balls::shooters`]); each turn still on the page's aim ring glow ([`balls::ring_glow`]), its shots' heads' lights
/// and glows and its hits' emitters and glows ([`shots::lights`]), and its special's sight's ([`specials::lights`]);
/// and the K.O.'s emitter and glow ([`shatter::ko_light`]).
fn lights(d: &Draw, standing: &[PageBall], dim: f64, struck: &Struck) -> (Vec<Emitter>, Vec<Emitter>, Vec<Glow>) {
    let (mut emitters, mut heads, mut glows) = (Vec::new(), Vec::new(), Vec::new());
    balls::shooters(d, standing, dim, &mut emitters);
    for k in d.turns() {
        if !struck.unringed.contains(&k) {
            balls::ring_glow(d, k, &mut glows);
        }
        shots::lights(d, k, struck, &mut heads, &mut emitters, &mut glows);
        if !struck.draws(k) {
            specials::lights(d, k, &mut heads, &mut emitters, &mut glows);
        }
    }
    shatter::ko_light(d, &mut emitters, &mut glows);
    (emitters, heads, glows)
}

/// How strong the room's light is in a lights-out's dark `dim` (0 to 1, [`World::dim`]): `1 - 0.75 dim`. The world's
/// ambient, key and side lights take it ([`World::light`]), and so do the shooters' glow and light
/// ([`balls::glass`], [`balls::shooters`]).
pub(crate) fn lamp(dim: f64) -> f64 {
    1.0 - DIM * dim
}

/// How strong the light is on the glass balls in a lights-out's dark `dim` ([`super::world`] dims them), and on what
/// stands on them that is not light itself, a dome's glass and a frozen ball's ice ([`balls::states`]): `1 - 0.5 dim`.
pub(crate) fn glass_lamp(dim: f64) -> f64 {
    1.0 - GLASS_DIM * dim
}

/// How much of the light on the page, where the key is at its strongest, a full shadow takes away in the mood `m`, a
/// share a channel.
pub(super) fn full_shadow(m: &Mood) -> [f64; 3] {
    std::array::from_fn(|c| SHADE.0 * m.key[c] / (m.amb[c] + m.key[c]))
}

/// How dark a ball's shadow with the radius `r` is `d` off its middle, 0 to 1: dark under the ball, gone 1.3 radii out.
pub(super) fn penumbra(r: f64, d: f64) -> f64 {
    1.0 - ss(PENUMBRA.0 * r, PENUMBRA.1 * r, d)
}

/// How much of the point light `e`'s light reaches the surface point `q` facing `n` (a unit normal).
fn reach(e: &Emitter, q: [f64; 3], n: [f64; 3]) -> f64 {
    let v = sub3(e.at, q);
    let d = dot3(v, v).sqrt().max(1e-6);
    let r = d / e.r;
    (0.3 + 0.7 * (dot3(n, v) / d).max(0.0)) / (1.0 + r * r)
}

/// The paper lit: its colour before light `alb` times its `light` (the room's and the emitters'), and the shots' heads'
/// light `heads` on it eased off as the paper nears [`BURN`] in luma, so a head never burns the paper it lights white:
/// their colour added in full where the paper is dark, as much as `room (1 - exp(-a / room)) / a` of it where it is
/// lit, `a` the luma it would add and `room` how far the paper's luma lies under [`BURN`], none at all from there up.
fn eased(alb: [f64; 3], light: [f64; 3], heads: [f64; 3]) -> [f64; 3] {
    let lit: [f64; 3] = std::array::from_fn(|c| alb[c] * light[c]);
    let add: [f64; 3] = std::array::from_fn(|c| alb[c] * heads[c]);
    let (a, room) = (luma(add), BURN - luma(lit));
    let k = if a > 0.0 && room > 0.0 {
        room * (1.0 - dmath::exp(-a / room)) / a
    } else {
        0.0
    };
    std::array::from_fn(|c| lit[c] + add[c] * k)
}

/// Rec. 601 luma.
pub(super) fn luma(c: [f64; 3]) -> f64 {
    0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
}

/// The colour `col` raised to luma [`LIFT`] at the least, its hue kept: scaled up as far as its brightest channel lets
/// it, then mixed toward white; a colour already that bright as it is. Every side colour drawn as light or as words
/// goes through it, so a near-black side still shoots light (and black lifts to a grey).
pub(crate) fn lifted(col: [f64; 3]) -> [f64; 3] {
    let l = luma(col);
    if l >= LIFT - 1e-9 {
        return col;
    }
    let top = col[0].max(col[1]).max(col[2]);
    let scaled = if l > 0.0 && top > 0.0 {
        let k = (LIFT / l).min(255.0 / top);
        col.map(|c| c * k)
    } else {
        [0.0; 3]
    };
    let l = luma(scaled);
    if l >= LIFT - 1e-9 {
        return scaled;
    }
    let t = (LIFT - l) / (255.0 - l);
    scaled.map(|c| c + (255.0 - c) * t)
}

/// A frame's page before light ([`Unlit::new`]): the paper's colours, the ink's singe and the cover's relief.
pub(crate) struct Unlit {
    /// The paper's colours before light, a screen pixel each: the bare page, the bites' scorch and torn rims on it, and
    /// the specials' marks.
    paper: Rgb8,
    /// What the page's steps left: the ink's singe.
    page: Settled,
    /// The cover's relief over the page the frame reads.
    fields: Fields,
}

impl Unlit {
    /// The page of the world `w` before light: the bare page through its camera ([`super::paper::Paper::view`]),
    /// scorched and torn where the bites reached ([`Settled::scorch`]), with the specials' marks on it if `marks`
    /// ([`specials::marks`]), and the cover's relief at the frame's time over the page it reads ([`World::seen`]).
    fn new(w: &World, marks: bool) -> Unlit {
        let mut unlit = Unlit::on(w.d.pic.paper.view(w.d.view), w.d, marks, w.seen(), &w.struck.marks);
        w.struck.paint(&mut unlit.paper);
        unlit
    }

    /// The page of the frame `d` before light on its bare `paper`, its cover's relief read over the page rectangle
    /// `seen`.
    fn on(mut paper: Rgb8, d: &Draw, marks: bool, seen: [f64; 4], shown: &[usize]) -> Unlit {
        let page = scorched(&mut paper, d, marks, shown);
        Unlit {
            paper,
            page,
            fields: d.pic.scene.relief.at(d.p, seen),
        }
    }

    /// The ink's colour before light at the screen pixel (`sx`, `sy`): [`INK_ALB`], singed as far as the bites singed
    /// it there.
    fn ink(&self, sx: usize, sy: usize) -> [f64; 3] {
        singed(&self.page, sx, sy)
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

    /// Its colours before light through the camera `view`, in the screen box `b` (its first column and row, and one past
    /// its last): at each pixel's middle the ink where the relief holds ink, and the paper elsewhere.
    #[cfg(test)]
    fn albedo(mut self, view: (f64, f64, f64), [x0, y0, x1, y1]: [usize; 4]) -> Rgb8 {
        for sy in y0..y1 {
            for sx in x0..x1 {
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

/// The bare page `paper` through the camera of `d` as it is at the frame's time, before light: scorched and torn where
/// the bites reached ([`Settled::scorch`]), with the specials' marks on it if `marks` ([`specials::marks`]); and what
/// the page's steps left, for the ink's singe.
fn scorched(paper: &mut Rgb8, d: &Draw, marks: bool, shown: &[usize]) -> Settled {
    let page = d.pic.scene.page.settled(d);
    page.scorch(paper);
    if marks {
        specials::marks(paper, d, &page, shown);
    }
    page
}

/// The column (or row) `by` pixels from `s`, on a picture `n` across (or down).
fn moved(s: usize, by: f64, n: usize) -> usize {
    (s as f64 + 0.5 + by).clamp(0.0, n as f64 - 1.0) as usize
}

/// The ink's colour before light at the screen pixel (`sx`, `sy`): [`INK_ALB`], singed as far as the bites of `page`
/// singed it there.
fn singed(page: &Settled, sx: usize, sy: usize) -> [f64; 3] {
    let k = page.singe(sx, sy);
    std::array::from_fn(|c| INK_ALB[c] + (SINGED_INK[c] - INK_ALB[c]) * k)
}

/// The page small and flat, as the frame's world `w` lights it, for the mini-map: seen through the camera `view`,
/// `bare` the bare page through it, inside the screen box `b` (what is outside it is left as `bare`). Its colours
/// before light are the big page's ([`scorched`]), the ink on them as much as `cover` says covers each pixel of the box
/// (0 to 1, the box's first pixel its first), but it lies flat: no relief, and none of the balls' or the notes'
/// shadows, so it needs nothing of the relief but its mask ([`super::relief::Relief::small`]). Its light is the
/// frame's ([`World::light`]: the pool the camera pulls, the emitters, the heads and a lights-out's dark), dithered in
/// steps of 5 and graded as the kit grades the frame.
pub(crate) fn flat_view(
    w: &World,
    view: (f64, f64, f64),
    bare: &Rgb8,
    cover: impl Fn(usize, usize) -> f64,
    [x0, y0, x1, y1]: [usize; 4],
) -> Rgb8 {
    let mut img = bare.clone();
    let page = scorched(&mut img, &Draw { view, ..*w.d }, true, &[]);
    let mut lit = Img::new(x1 - x0, y1 - y0, 3);
    for sy in y0..y1 {
        for sx in x0..x1 {
            let (paper, ink, k) = (img.px(sx, sy), singed(&page, sx, sy), cover(sx - x0, sy - y0));
            let alb = std::array::from_fn(|c| f64::from(paper[c]) + (ink[c] - f64::from(paper[c])) * k);
            let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
            let (light, heads, _, _) = w.light([x, y, 0.0], [0.0, 0.0, 1.0], 0.0, 0.0);
            let bayer = BAYER[sy % 4][sx % 4];
            for (o, c) in lit.px_mut(sx - x0, sy - y0).iter_mut().zip(eased(alb, light, heads)) {
                *o = np::floor_dither_step(c, STEP, bayer);
            }
        }
    }
    let (contrast, sat, black, gamma) = GRADE;
    let lit = post::grade(&lit, contrast, sat, black, gamma);
    for sy in y0..y1 {
        for sx in x0..x1 {
            for (o, &c) in img.px_mut(sx, sy).iter_mut().zip(lit.px(sx - x0, sy - y0)) {
                *o = np::clip_u8(c);
            }
        }
    }
    img
}

/// The page's colours before light through the frame's camera: the bare page, the bites scorched into it, the
/// specials' marks if `marks`, and the ink ([`INK_ALB`], singed near the bites) where the cover's relief stands at each
/// pixel's middle ([`Unlit`]). (The lit page lights them where it samples them; the tests read them here.)
#[cfg(test)]
pub(crate) fn albedo_view(w: &World, marks: bool) -> Rgb8 {
    Unlit::new(w, marks).albedo(w.d.view, [0, 0, W, H])
}

/// [`albedo_view`] of the frame `d` in the screen box `b` alone (its first column and row, and one past its last), black
/// outside it: for the tests that look at a few pixels of many frames, at the cost of those pixels.
#[cfg(test)]
pub(crate) fn albedo_in(d: &Draw, marks: bool, b: [usize; 4]) -> Rgb8 {
    let [x0, y0, x1, y1] = b;
    let mut bare = Img::new(W, H, 3);
    if let Some(lens) = d.pic.paper.lens(d.view) {
        for sy in y0..y1 {
            for sx in x0..x1 {
                let c = d.pic.paper.at(&lens, sx, sy).map(|v| (v + 0.5).clamp(0.0, 255.0) as u8);
                bare.px_mut(sx, sy).copy_from_slice(&c);
            }
        }
    }
    let (left, top) = to_page(d.view, x0 as f64, y0 as f64);
    let (right, bottom) = to_page(d.view, x1 as f64, y1 as f64);
    Unlit::on(bare, d, marks, [left, top, right, bottom], &[]).albedo(d.view, b)
}

/// Whether the page point (`x`, `y`) lies on the page.
fn on_page(x: f64, y: f64) -> bool {
    (0.0..PAGE_W).contains(&x) && (0.0..PAGE_H).contains(&y)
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

pub(super) fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `v` scaled to length 1 (a zero vector stays near zero).
pub(super) fn norm3(v: [f64; 3]) -> [f64; 3] {
    let n = dot3(v, v).sqrt().max(1e-9);
    [v[0] / n, v[1] / n, v[2] / n]
}

/// `x` to the whole power `n`, by squaring: the same bits on every PC.
pub(super) fn ipow(mut x: f64, mut n: u32) -> f64 {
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
    fn a_dark_colour_is_lifted_keeping_its_hue() {
        // luma 110 at the least, in range, the hue kept (the channels' order and where the middle one lies between the
        // others); a colour already that bright as it is
        let luma = |c: [f64; 3]| 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
        let hue = |c: [f64; 3]| {
            let (top, low) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
            (top - low > 1e-9).then(|| c.map(|v| (v - low) / (top - low)))
        };
        for c in [
            [24.0, 20.0, 30.0],
            [0.0, 0.0, 0.0],
            [60.0, 110.0, 230.0],
            [120.0, 10.0, 10.0],
            [5.0, 60.0, 5.0],
            [0.0, 0.0, 255.0],
        ] {
            let up = lifted(c);
            assert!(luma(up) >= 110.0 - 1e-9, "{c:?} lifted to {up:?}");
            assert!(up.iter().all(|v| (0.0..=255.0).contains(v)), "{c:?} lifted to {up:?}");
            match (hue(c), hue(up)) {
                (Some(a), Some(b)) => assert!(a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-9), "{c:?} to {up:?}"),
                (None, None) => {}
                _ => panic!("{c:?} lifted to {up:?}"),
            }
            let again = lifted(up);
            assert!(
                again.iter().zip(up).all(|(a, b)| (a - b).abs() < 1e-9),
                "{up:?} lifted again to {again:?}"
            );
        }
        for c in [[230.0, 60.0, 60.0], [250.0, 246.0, 236.0], [255.0, 255.0, 255.0]] {
            assert_eq!(lifted(c), c);
        }
    }

    #[test]
    fn a_heads_light_eases_off_on_lit_paper() {
        // a head's light in full on dark paper (all but a few per cent), eased toward BURN on lit paper and never past
        // it, more light never lifting it less; none on paper already past BURN, and no light, no change
        let alb = [236.0, 228.0, 208.0];
        let lit = |light: f64| alb.map(|c| c * light);
        let dark = eased(alb, [0.1; 3], [0.05; 3]);
        let full: [f64; 3] = std::array::from_fn(|c| alb[c] * 0.15);
        let most = |c: usize| lit(0.1)[c] + 0.95 * (full[c] - lit(0.1)[c]);
        assert!(
            (0..3).all(|c| dark[c] <= full[c] + 1e-9 && dark[c] >= most(c)),
            "{dark:?}"
        );
        let mut last = luma(lit(0.85));
        assert!(last < BURN, "{last}");
        for k in 1..=400 {
            let up = eased(alb, [0.85; 3], [f64::from(k) * 0.02; 3]);
            assert!(luma(up) >= last && luma(up) < BURN, "{k}: {}", luma(up));
            assert!(k > 3 || luma(up) > last + 0.5, "{k}: {}", luma(up));
            last = luma(up);
        }
        assert!(BURN - last < 1.0, "{last}");
        assert!(luma(lit(1.0)) > BURN);
        assert_eq!(eased(alb, [1.0; 3], [3.0; 3]), lit(1.0));
        assert_eq!(eased(alb, [0.85; 3], [0.0; 3]), lit(0.85));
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
