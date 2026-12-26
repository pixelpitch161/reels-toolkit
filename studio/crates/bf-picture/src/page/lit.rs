//! The lit page (the Bar Fight look plan; look spike 2): one frame's world and the light it is drawn in.
//!
//! A frame's [`World`] holds the place's light as it is at the frame's time ([`Lamp`]): the lamp hanging over whoever
//! plays, its pool, its cone and the night outside it, a light in each side's colour at each end of the field, the eye
//! over the view's middle, how dark a lights-out has the room ([`World::dim`]: the ambient, the key and the side lights
//! are [`lamp`] as strong), and the frame's own lights: its emitters (point lights over the page: a shooting ball, each
//! fresh hit, the specials' sights, the K.O.), its shots' heads' lights and the glows the page files (each head's, along
//! each trail, each fresh hit's, the sights', the K.O.'s). [`World::new`] gathers those and makes each as strong as the
//! mood's [`Mood::glow_k`] says, the one place it is applied. Its stages mirror the kit's hooks:
//!
//! - [`World::backdrop`]: the lit page pass, the page and the place round it lit per pixel and dithered in steps of 5
//!   as Boxing's canvas is. What stands on the counter is drawn first ([`Stands`]) and the pixels it takes are
//!   done, but where the page shows through clear glass. The paper's colours before light are the bare page's, bitten
//!   and scorched, and marked ([`Unlit`]); its edge is bevelled. The cover stands on it in relief ([`super::relief`]):
//!   its ink raised to its height, its normal leaning down its slope, glossy, singed near the bites, with a dark line
//!   round it and, where its rim faces a light, a lit one; on the paper round it its shadow, cast away from the lamp,
//!   and its ambient occlusion. A note that a blow has tossed is looked up where it came from ([`Hops`]), its shadow
//!   stays on the paper; paper that a show moves brings its print with it and lies in the light of the place it is at. A
//!   fresh bite's ember adds its light on its rim ([`World::embers`]). Off the page lies the counter ([`Ground`]). The
//!   balls float [`HB`] over the paper: each casts a soft shadow away from the lamp, held close under it, and darkens the
//!   page round its middle ([`World::ball_shade`]), on the paper and the ink.
//!   However many lights meet on it, the paper never burns white ([`knee`]).
//! - [`World::over_world`]: what is drawn over the page and the balls, its light added, what is solid of it mixed in:
//!   each turn's special's sight ([`specials::sights`]), what the balls wear ([`strike::signs`]), then the shots each
//!   turn's special drops ([`specials::drops`]) and its other shots ([`super::shots::fly`]).
//! - [`World::glows`]: the glows the page files.
//!
//! The kit runs the stages as its hooks ([`super::world`]): the backdrop, on it the balls, what lives on the page over
//! them, `over_world`, the glows, then Boxing's bloom, grade, vignette (the mood's) and top scrim. What the balls lose
//! ([`super::strike::litter`]) goes between them: what lies on the page under the balls, what flies over them.
//!
//! A side's colour drawn as light or as words is [`lifted`] first: raised to luma 110 at the least, its hue kept, so a
//! near-black side still shoots light.
//!
//! The light at a surface point `q` facing `n`, with its shadow and ambient occlusion (`ao`):
//!
//! ```text
//! pool  = spill + (1 - spill)((1 - shade)(1 - smoothstep(pool.0, pool.1, d)) + shade (1 - smoothstep(.8 pool.1,
//!         .86 pool.1, d))), d = |(x, y) - aim| on the screen
//! room  = (1 - 0.72 dim) cone(x, y)
//! light = room (amb (1 - ao) + key max(n.l, 0) pool (1 - 0.85 shadow)
//!         + each side: rgb max(n.v / |v|, 0) / (1 + (|v| / side_r)^2) side_k (1 - 0.4 ao))
//!       + each emitter: rgb (0.3 + 0.7 max(n.v / |v|, 0)) / (1 + (|v| / r)^2) (1 - (|v| / 4r)^2)^2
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
//! gloss = 255 room key (max(n.h, 0)^40 0.60 tilt + max(n.h, 0)^700 0.42 + max(n.h, 0)^8 0.010) pool (1 - 0.85 shadow),
//!         tilt = smoothstep(0.02, 0.22, 1 - n.z)
//! rim   = each side: 255 room rgb max(n.h_side, 0)^9 0.55 side_k / (1 + (d / side_r)^2)
//! ```
//!
//! with `h_side` the half vector between the side light's direction and straight up, `d` how far off it lies across
//! the page. On the paper a note's shadow is its soft copy looked up `0.9 NOTE_H d_key / key_z` toward the key, 6.5
//! units at the most, `clamp((soft - 0.08) 1.9, 0, 1)`, and its ambient occlusion `0.55 soft` there. Space is the page's: x across and y
//! down in page units, z up from the paper.

use bf_barfight::page::{PAGE_H, PAGE_W};
use bf_core::dmath;

use super::balls::{self, PageBall};
use super::bites::{self, EMBER_S, SINGED_INK};
use super::camera::to_page;
use super::hops::Hops;
use super::lamp::Lamp;
use super::mat::{self, Mat};
use super::paper;
use super::place::{Ground, Stands};
use super::pose::{self, Stance};
use super::relief::{BEVEL_K, Fields, INK_ALB, NOTE_H};
use super::shots::{self, Settled};
use super::strike::{self, Struck};
use super::strings::Strings;
use super::{Draw, Mood, specials};
use crate::config::{BAYER, H, W, lerp, ss};
use crate::img::{Img, Rgb8};
use crate::np;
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
/// The fibres of the page's torn edge: their colour, and the light they have of their own in the dark and the share of the
/// place's light they take besides.
const FIBRE: [f64; 3] = [255.0, 244.0, 220.0];
const FIBRE_LIGHT: (f64, f64) = (0.42, 0.62);
/// The page's bevelled edge: how far in from the edge it runs, and how far its normal leans out there.
const BEVEL: (f64, f64) = (1.4, 0.9);
/// How much a full shadow takes of the key, and a full ambient occlusion of the side lights.
const SHADE: (f64, f64) = (0.85, 0.4);
/// How much of the room's light a lights-out takes at its darkest ([`lamp`]), and how much of the light on the glass
/// balls and on what stands on them ([`glass_lamp`]): less, so the fighters still read in the dark.
const DIM: f64 = 0.72;
const GLASS_DIM: f64 = 0.5;
/// Where the edge of the lamp's shade falls in its pool, shares of the pool's second radius.
const SHADE_EDGE: (f64, f64) = (0.80, 0.86);
/// The knee: from this brightest channel up a colour is pressed together, so much more at the most, the faster the
/// smaller the third number; its hue stays.
const KNEE: (f64, f64, f64) = (212.0, 42.0, 55.0);
/// The eye's height over the view's middle.
const EYE_Z: f64 = 700.0;
/// A side light's strength over its colour's largest channel (Boxing's corner lights).
const SIDE_GAIN: f64 = 1.1;
/// The lit page's steps: Boxing's canvas is dithered in steps of 5.
pub(super) const STEP: f64 = 5.0;
/// The ink's height for its light at the least, a share of its full height.
const LOW: f64 = 0.5;
/// Half the step the ink's slope is taken over, in page units.
const SLOPE: f64 = 0.5;
/// The ink's gloss: the half vector's powers and strengths of its sharp highlight (where its bevel tilts toward the
/// key), its pin and its glaze; and where the tilt comes in.
const GLOSS: [(u32, f64); 3] = [(40, 0.60), (700, 0.42), (8, 0.010)];
const TILT: (f64, f64) = (0.02, 0.22);
/// A side light's rim on the ink: its power and strength.
const RIM: (u32, f64) = (9, 0.55);
/// A note's shadow on the paper: how far toward the key its soft copy is looked up, a share of how far its height
/// throws it, and how far at the most (page units); the soft copy's floor and gain. And its ambient occlusion's share of
/// the soft copy.
const SHADOW: (f64, f64, f64, f64) = (0.9, 6.5, 0.08, 1.9);
const AO: f64 = 0.55;
/// The crisp edge of the raised ink, a pixel wide: how much of the paper's light the line round it leaves; the colour
/// and strength of its rim where that faces the lamp, and from which facing on; and the same for a side light's, with
/// how far across the page it reaches.
const OUTLINE: f64 = 0.42;
const LAMP_LINE: ([f64; 3], f64, f64) = ([255.0, 212.0, 150.0], 0.80, 0.35);
const SIDE_LINE: (f64, f64, f64, f64) = (230.0, 0.55, 0.55, 210.0);
/// The light on the edge of the lamp's cone: a thin bright line round the ball it stands over.
const CONE_LINE: [f64; 3] = [128.0, 110.0, 75.0];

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
    /// The mood the frame is lit in: the picture's, as the lamp has it now ([`Lamp::mood`]).
    pub mood: Mood,
    /// What the light of the place does now.
    pub lamp: Lamp,
    /// Where the key's pool is aimed, a page point.
    pub aim: (f64, f64),
    /// Where the key hangs.
    pub key: [f64; 3],
    /// The side lights, side A's (left of the page) and side B's (right): each one's point and light.
    pub sides: [([f64; 3], [f64; 3]); 2],
    /// The eye, over the view's middle, for the ink's gloss.
    pub eye: [f64; 3],
    /// The point lights over the page: a shooting ball's, a special's ([`World::new`]).
    pub emitters: Vec<Emitter>,
    /// Each shot's head's light over the page ([`World::new`]): point lights too, eased on the paper ([`eased`]).
    pub heads: Vec<Emitter>,
    /// The glows the page files: each shot's head's and along its trail ([`World::new`]).
    glows: Vec<Glow>,
    /// The video's time, which runs on while the picture stands still on a blow.
    pub now: f64,
    /// The balls standing on the page, floating at [`HB`] and casting their shadows on it, each where it stands in the
    /// frame, and how it stands ([`super::pose::stand`]).
    pub balls: Vec<PageBall>,
    pub stances: Vec<Stance>,
    /// The mats the match's balls stand on ([`balls::mats`]).
    pub mats: Vec<Mat>,
    /// How dark a lights-out has the room, 0 to 1 ([`specials::dim`]): the ambient, the key and the side lights are
    /// [`lamp`] of it as strong, on the page, the ink and the desk, their gloss and sheen too.
    pub dim: f64,
    /// What the fighters' shows draw in the frame ([`super::strike`]): nothing for fighters without one.
    pub struck: Struck,
}

impl<'a> World<'a> {
    /// The world of the frame `d`, its shows at the video's time `now` (`None`: at the picture's): the light of the place
    /// as it is now ([`Lamp`]), a lights-out's dark ([`specials::dim`]), the balls standing on the page, and the frame's
    /// own lights ([`lights`]), each emitter's and each head's light and each glow's strength times the mood's `glow_k`:
    /// the one place it is applied.
    pub(crate) fn new(d: &'a Draw<'a>, now: Option<f64>) -> World<'a> {
        let lamp = Lamp::at(d);
        let (mood, aim) = (lamp.mood, lamp.aim);
        let (cx, cy, _) = d.view;
        let key = [aim.0 + mood.key_off[0], aim.1 + mood.key_off[1], mood.key_off[2]];
        // each side's colour over its largest channel, as Boxing's corner lights (a black side lights nothing)
        let side = |k: usize| {
            let col = d.pic.art.colors[k].map(f64::from);
            let top = col[0].max(col[1]).max(col[2]).max(1.0);
            col.map(|c| c / top * SIDE_GAIN)
        };
        let sides = [
            ([mood.side_in, PAGE_H / 2.0, mood.side_h], side(0)),
            ([PAGE_W - mood.side_in, PAGE_H / 2.0, mood.side_h], side(1)),
        ];
        let now = now.unwrap_or(d.p);
        let struck = strike::gather(d, now, (key[0], key[1]));
        let (balls, stances) = pose::stand(d, now, &struck);
        let mats = (balls::mats(d, now, &balls, &stances).into_iter().enumerate())
            .filter(|(ball, _)| !struck.unmatted.contains(ball))
            .map(|(_, mat)| mat)
            .collect();
        let dim = specials::dim(d, &struck.turns).max(struck.dim);
        let (mut emitters, mut heads, mut glows) = lights(d, &balls, dim, &struck);
        let shine = mood.glow_k;
        for e in emitters.iter_mut().chain(&mut heads) {
            e.rgb = e.rgb.map(|c| c * shine);
        }
        for g in &mut glows {
            g.inten *= shine;
        }
        struck.glows(shine, &mut glows);
        World {
            d,
            mood,
            lamp,
            aim,
            key,
            sides,
            eye: [cx, cy, EYE_Z],
            emitters,
            heads,
            glows,
            now,
            balls,
            stances,
            mats,
            dim,
            struck,
        }
    }

    /// The lit page pass into `arr` (360 x 640 RGB, 0 to 255 a channel before the clip): each pixel that something on the
    /// counter takes as that was drawn, and every other one the page lit (the raised ink with its crisp edge, or the
    /// paper in the ink's shadow) with the fresh bites' embers on it, or the counter and what lies round it where the
    /// page does not reach, the brightest pressed together ([`knee`]) and dithered in steps of 5. Each pixel is its
    /// middle's; one the page's edge crosses is mixed by how much of it the page covers.
    pub(crate) fn backdrop(&self, arr: &mut Img<f32>) {
        let unlit = Unlit::new(self);
        let embers = self.embers();
        let view = self.d.view;
        let middle = |sx: usize, sy: usize| to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
        let (mx, my) = to_page(view, W as f64 / 2.0, H as f64 / 2.0);
        let swells = self.struck.swells(norm3(sub3(self.key, [mx, my, 0.0])));
        // where a strike's swell runs under the paper, what shows there is printed a little way off
        let swell = |sx: usize, sy: usize| {
            let (x, y) = middle(sx, sy);
            swells.as_ref().and_then(|s| s.at(x, y).filter(|_| on_page(x, y)))
        };
        let (stands, ground) = (Stands::new(self), Ground::new(self));
        let strings = Strings::new(self.d);
        // which pixels are ink, for the line round it
        let mut inked = vec![false; W * H];
        for sy in 0..H {
            for sx in 0..W {
                let (x, y) = middle(sx, sy);
                if on_page(x, y) && !stands.hides(sx, sy) && !unlit.covered(sx, sy) {
                    let (bx, by) = swell(sx, sy).map_or((0.0, 0.0), |s| s.by);
                    inked[sy * W + sx] = on_page(x + bx, y + by) && unlit.inked(x + bx, y + by).is_some();
                }
            }
        }
        let beside = |sx: usize, sy: usize, what: bool| {
            let i = sy * W + sx;
            (sx > 0 && inked[i - 1] == what)
                || (sx + 1 < W && inked[i + 1] == what)
                || (sy > 0 && inked[i - W] == what)
                || (sy + 1 < H && inked[i + W] == what)
        };
        for sy in 0..H {
            for sx in 0..W {
                let stood = stands.at(sx, sy);
                if let Some((c, _)) = stood.filter(|_| stands.hides(sx, sy)) {
                    arr.px_mut(sx, sy).copy_from_slice(&c);
                    continue;
                }
                let (x, y) = middle(sx, sy);
                let (ink, on_mat) = (inked[sy * W + sx], unlit.covered(sx, sy));
                // how much of the pixel the page covers, and how much of that its printed face
                let (sheet, face) = paper::torn(x, y);
                let [on, face] = [sheet, face].map(|into| (into * view.2 + 0.5).clamp(0.0, 1.0));
                let shade = stands.shade(sx, sy);
                let mut col = [0.0; 3];
                if on_mat {
                    let a = unlit.paper.px(sx, sy);
                    col = mat::lit(self, x, y, [a[0], a[1], a[2]].map(f64::from));
                } else if on > 0.0 {
                    let swell = swell(sx, sy);
                    let (bx, by) = swell.map_or((0.0, 0.0), |s| s.by);
                    // (nothing comes from outside the picture: there the paper shows its own print)
                    let (px, py) = match swell {
                        Some(_) => from_there(sx, sy, bx * view.2, by * view.2).unwrap_or((sx, sy)),
                        None => (sx, moved(sy, -strings.by(x, y) * view.2, H)),
                    };
                    // (what a mat covers there does not show here)
                    let (px, py) = if unlit.covered(px, py) { (sx, sy) } else { (px, py) };
                    let q = ((x + bx).clamp(0.0, PAGE_W - 1e-6), (y + by).clamp(0.0, PAGE_H - 1e-6));
                    col = if ink {
                        // (one in the air is lit where it is, and shaped as where it came from)
                        let from = unlit.inked(q.0, q.1).unwrap_or(q);
                        let (ix, iy) = (
                            moved(px, (from.0 - q.0) * view.2, W),
                            moved(py, (from.1 - q.1) * view.2, H),
                        );
                        self.ink(
                            &unlit.fields,
                            (x, y),
                            from,
                            unlit.ink(ix, iy),
                            shade,
                            beside(sx, sy, false),
                        )
                    } else {
                        let a = unlit.paper.px(px, py);
                        let lit = self.paper(&unlit.fields, (x, y), q, [a[0], a[1], a[2]].map(f64::from), shade);
                        let lit = stands.wet(x, y, self.starred(x, y, lit));
                        lit.map(|c| if beside(sx, sy, true) { c * OUTLINE } else { c })
                    };
                    if let Some(s) = swell {
                        col = if s.gone {
                            strike::DESK
                        } else {
                            col.map(|c| c * s.lit + s.glint)
                        };
                    }
                }
                if on > 0.0 && face < 1.0 && !on_mat {
                    let fibre = self.fibre((x, y), sheet, shade);
                    col = std::array::from_fn(|c| lerp(fibre[c], col[c], face));
                }
                if on < 1.0 && !on_mat {
                    let off = ground.at(self, sx, sy, shade);
                    col = std::array::from_fn(|c| lerp(off[c], col[c], on));
                }
                if self.struck.light.is_some() || self.struck.behind.is_some() {
                    if !on_mat && !ink {
                        col = self.struck.backed(sx, sy, col);
                    }
                    col = self.struck.shone(sx, sy, col, ink);
                }
                if let Some(embers) = embers.as_ref().filter(|_| on_page(x, y)) {
                    for (c, e) in col.iter_mut().zip(embers[sy * W + sx]) {
                        *c += e;
                    }
                }
                let (glow, rim) = (ground.glow(sx, sy), self.lamp.rim(x, y, view.2));
                for (c, v) in col.iter_mut().enumerate() {
                    *v += glow[c] + CONE_LINE[c] * rim;
                }
                if let Some((c, through)) = stood {
                    // clear glass over it
                    col = std::array::from_fn(|k| col[k] * f64::from(through) + f64::from(c[k]));
                }
                let bayer = BAYER[sy % 4][sx % 4];
                for (o, c) in arr.px_mut(sx, sy).iter_mut().zip(knee(col)) {
                    *o = np::floor_dither_step(c, STEP, bayer) as f32;
                }
            }
        }
    }

    /// The lit paper `c` at the page point (`x`, `y`) with the winner's star on it, in the lamp's colour and a little of
    /// the winners'.
    fn starred(&self, x: f64, y: f64, c: [f64; 3]) -> [f64; 3] {
        let ray = self.lamp.star.map_or(0.0, |star| star.ray(x, y));
        let Some(side) = self.d.m().winner.filter(|_| ray > 0.0) else {
            return c;
        };
        let own = self.d.color(side);
        let top = own[0].max(own[1]).max(own[2]).max(1.0);
        std::array::from_fn(|i| c[i] + ray * lerp(STAR[i], STAR[0] * own[i] / top, 0.4))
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
        (SHADOW.0 * NOTE_H * dk / self.key[2].max(1e-6)).min(SHADOW.1)
    }

    /// The light the fresh bites give off on the page, a screen pixel at a time (row by row): each tear's ember on its
    /// rim in its shooter's colour while it is fresh ([`bites::glow`], on the edge of the tear's bites together).
    /// `None` while no bite is fresh, or none of a turn that burns.
    pub(crate) fn embers(&self) -> Option<Vec<[f64; 3]>> {
        let (d, p) = (self.d, self.d.p);
        let mut out: Option<Vec<[f64; 3]>> = None;
        let glows = |tear: &bites::Tear| p < tear.t() + EMBER_S && !self.struck.cold.contains(&tear.turn);
        for tear in (d.pic.scene.bites.tears_done(p)).filter(glows) {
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
    /// the page wears ([`strike::signs`]), then the shots each turn's special drops ([`specials::drops`]) and its
    /// other shots ([`shots::fly`]): a shot in the air is nearer the camera than the balls and their domes.
    pub(crate) fn over_world(&self, arr: &mut Img<f32>) {
        let d = self.d;
        let old = |k: &usize| !self.struck.draws(*k);
        for k in d.turns().filter(old) {
            specials::sights(arr, self, k);
        }
        strike::signs::over(arr, self);
        for k in d.turns() {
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

    /// How much of the key reaches the page point (`x`, `y`): all of it within the pool's first radius round its aim (on
    /// the screen), falling to the spill's share from its second out, a share of it ending at the edge of the lamp's
    /// shade.
    fn pool(&self, x: f64, y: f64) -> f64 {
        let (dx, dy) = (x - self.aim.0, y - self.aim.1);
        let m = &self.mood;
        let (near, far) = m.pool;
        let r = (dx * dx + dy * dy).sqrt() * self.d.z();
        if r >= far {
            return m.spill;
        }
        let k = 1.0 - ss(near, far, r);
        let shade = 1.0 - ss(SHADE_EDGE.0 * far, SHADE_EDGE.1 * far, r);
        m.spill + (1.0 - m.spill) * lerp(k, shade, m.shade)
    }

    /// How much of the lamp there is at the page point (`x`, `y`): its pool, less outside its cone and in a lights-out.
    pub(super) fn lit_by_lamp(&self, x: f64, y: f64) -> f64 {
        self.pool(x, y) * self.lamp.cone(x, y, self.d.z())[0][1] * lamp(self.dim)
    }

    /// The light on a thing standing at the page point (`x`, `y`), as a painter would take it for the whole of it: the
    /// direction the lamp's light comes from, how much of the lamp reaches it, the colour of the room round it and that
    /// of the lamp on it.
    pub(super) fn tint(&self, x: f64, y: f64) -> Tint {
        let q = [x, y, THING_Z];
        let pool = self.pool(x, y);
        // a thing stands up into the light: the cone takes less of it than of the paper
        let [cone, night] = (self.lamp.cone(x, y, self.d.z())).map(|c| lamp(self.dim) * lerp(1.0, c[1], 0.75));
        let mut amb = self.mood.amb.map(|c| c * night);
        for ((at, rgb), k) in self.sides.iter().zip(self.mood.side_k) {
            let v = sub3(*at, q);
            let r2 = dot3(v, v) / (self.mood.side_r * self.mood.side_r);
            for (o, c) in amb.iter_mut().zip(rgb) {
                *o += c * night * k * 0.55 / (1.0 + r2);
            }
        }
        for e in &self.emitters {
            let w = reach(e, q, [0.0, 0.0, 1.0]);
            for (o, c) in amb.iter_mut().zip(e.rgb) {
                *o += c * w;
            }
        }
        Tint {
            amb,
            key: self.mood.key.map(|c| c * pool * cone),
        }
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
    pub(super) fn shaded(&self, x: f64, y: f64) -> f64 {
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
        let [cone, night] = self.lamp.cone(q[0], q[1], self.d.z());
        let mut light: [f64; 3] = std::array::from_fn(|c| m.amb[c] * (1.0 - ao) * night[c] + m.key[c] * lit * cone[c]);
        for ((at, rgb), k) in self.sides.iter().zip(m.side_k) {
            let v = sub3(*at, q);
            let d2 = dot3(v, v).max(1e-12);
            let w = (dot3(n, v) / d2.sqrt()).max(0.0) / (1.0 + d2 / (m.side_r * m.side_r)) * k * (1.0 - SHADE.1 * ao);
            for ((o, c), left) in light.iter_mut().zip(rgb).zip(night) {
                *o += c * w * left;
            }
        }
        (light.map(|v| v * room), l, open)
    }

    /// The paper at the page point (`x`, `y`), its colour before light `alb`, the relief's fields `f` standing on it at
    /// `from` (another point where the paper has been moved): lit, its edge bevelled, in the notes' shadow (their soft
    /// copy looked up toward the key as far as their height throws it), the balls' ([`World::ball_shade`]) and what
    /// stands on the counter's (`shade`), and the darker of their ambient occlusions.
    fn paper(&self, f: &Fields, (x, y): (f64, f64), from: (f64, f64), alb: [f64; 3], shade: f64) -> [f64; 3] {
        let (dx, dy) = (self.key[0] - x, self.key[1] - y);
        let dk = (dx * dx + dy * dy).sqrt().max(1e-6);
        let off = self.thrown(dk);
        let soft = f.soft(from.0 + dx / dk * off, from.1 + dy / dk * off);
        let shadow = ((soft - SHADOW.2) * SHADOW.3).clamp(0.0, 1.0);
        let (ball, ball_ao) = self.ball_shade(x, y, 0.0);
        let ao = (AO * f.soft(from.0, from.1)).max(ball_ao);
        let shadow = shadow.max(ball).max(shade).max(self.shaded(x, y));
        let (light, heads, _, _) = self.light([x, y, 0.0], bevel(x, y), shadow, ao);
        eased(alb, light, heads)
    }

    /// The light fibres along the page's torn edge at the page point (`x`, `y`), `into` page units inside its outline: they
    /// stand up out of the paper and catch what light there is, so the sheet's edge shows in the dark too.
    fn fibre(&self, (x, y): (f64, f64), into: f64, shade: f64) -> [f64; 3] {
        let (light, _, _, _) = self.light([x, y, 0.0], [0.0, 0.0, 1.0], shade, 0.0);
        let grain = 0.90 + 0.16 * vnoise(x * 1.3, y * 1.3, 77);
        // (its very edge is thin: the dark under the page shows through)
        let thin = lerp(0.80, 1.0, ss(0.0, 1.4, into));
        let least = FIBRE_LIGHT.0 * lamp(self.dim) * (1.0 - 0.5 * shade);
        std::array::from_fn(|c| FIBRE[c] * grain * thin * (least + FIBRE_LIGHT.1 * light[c]))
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
        for b in &self.balls {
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

    /// The raised ink at the page point (`x`, `y`), its colour before light `alb`, the relief's fields `f` holding it at
    /// `from` (another point where the paper has been moved, or a note is in the air): standing at its height, its
    /// normal leaning down its slope (the bevel), lit in the balls' shade (their occlusion a share [`INK_AO`] as deep)
    /// and that of what stands on the counter (`shade`), with the key's gloss as the eye sees it and each side light's
    /// coloured rim; and where it is the ink's last pixel (`rim`), a lit line where it faces the lamp or a side light.
    fn ink(
        &self,
        f: &Fields,
        (x, y): (f64, f64),
        (fx, fy): (f64, f64),
        alb: [f64; 3],
        shade: f64,
        rim: bool,
    ) -> [f64; 3] {
        let m = &self.mood;
        let z = NOTE_H * f.height(fx, fy).max(LOW);
        let gx = (f.height(fx + SLOPE, fy) - f.height(fx - SLOPE, fy)) / (2.0 * SLOPE);
        let gy = (f.height(fx, fy + SLOPE) - f.height(fx, fy - SLOPE)) / (2.0 * SLOPE);
        let n = norm3([-BEVEL_K * gx, -BEVEL_K * gy, 1.0]);
        let q = [x, y, z];
        let (shadow, ao) = self.ball_shade(x, y, z);
        let shadow = shadow.max(shade).max(self.shaded(x, y));
        let (light, heads, l, open) = self.light(q, n, shadow, INK_AO * ao);
        let mut col: [f64; 3] = std::array::from_fn(|c| alb[c] * (light[c] + heads[c]));
        // the key's gloss: sharp where the bevel tilts toward the half vector, a pin and a glaze over all
        let e = norm3(sub3(self.eye, q));
        let nh = dot3(n, norm3([l[0] + e[0], l[1] + e[1], l[2] + e[2]])).max(0.0);
        let tilt = ss(TILT.0, TILT.1, 1.0 - n[2]);
        let [(p0, k0), (p1, k1), (p2, k2)] = GLOSS;
        let room = lamp(self.dim) * self.lamp.cone(x, y, self.d.z())[0][1];
        let gloss = (ipow(nh, p0) * k0 * tilt + ipow(nh, p1) * k1 + ipow(nh, p2) * k2) * open * room;
        for (o, k) in col.iter_mut().zip(m.key) {
            *o += 255.0 * k * gloss;
        }
        // each side light's rim
        for ((at, rgb), k) in self.sides.iter().zip(m.side_k) {
            let ls = norm3(sub3(*at, q));
            let hs = norm3([ls[0], ls[1], ls[2] + 1.0]);
            let (sx, sy) = (at[0] - x, at[1] - y);
            let r2 = (sx * sx + sy * sy) / (m.side_r * m.side_r);
            let s = room * ipow(dot3(n, hs).max(0.0), RIM.0) * RIM.1 * k / (1.0 + r2);
            for (o, c) in col.iter_mut().zip(rgb) {
                *o += 255.0 * c * s;
            }
        }
        if rim {
            // which way the ink's edge faces: down its slope
            let steep = (gx * gx + gy * gy).sqrt().max(1e-9);
            let faces = |at: &[f64; 3]| {
                let (dx, dy) = (at[0] - x, at[1] - y);
                let d = (dx * dx + dy * dy).sqrt().max(1e-6);
                (-(gx * dx + gy * dy) / (steep * d), d)
            };
            let (line, strong, from) = LAMP_LINE;
            if faces(&self.key).0 > from {
                let k = strong * self.pool(x, y) * room;
                col = std::array::from_fn(|c| lerp(col[c], line[c], k));
            }
            let (light, strong, from, wide) = SIDE_LINE;
            for ((at, rgb), side_k) in self.sides.iter().zip(m.side_k) {
                let (facing, d) = faces(at);
                if facing > from {
                    let k = (room * side_k * strong / (1.0 + (d / wide) * (d / wide))).min(0.8);
                    col = std::array::from_fn(|c| lerp(col[c], (rgb[c] * light).min(255.0), k));
                }
            }
        }
        col
    }
}

/// The frame `d`'s own lights at their own strength, before the mood's `glow_k`: its emitters, its shots' heads' lights
/// and its glows. The shooters' emitters (of the balls standing on the page, `standing`, in a lights-out's dark `dim`,
/// [`balls::shooters`]); each turn still on the page's shots' heads' lights and glows ([`shots::lights`]), and its
/// special's sight's ([`specials::lights`]). (A blow lights the page itself: [`super::strike`].)
fn lights(d: &Draw, standing: &[PageBall], dim: f64, struck: &Struck) -> (Vec<Emitter>, Vec<Emitter>, Vec<Glow>) {
    let (mut emitters, mut heads, mut glows) = (Vec::new(), Vec::new(), Vec::new());
    balls::shooters(d, standing, dim, &mut emitters);
    for k in d.turns() {
        shots::lights(d, k, struck, &mut heads, &mut glows);
        if !struck.draws(k) {
            specials::lights(d, k, &mut heads, &mut emitters, &mut glows);
        }
    }
    (emitters, heads, glows)
}

/// The light on a thing as a painter takes it ([`World::tint`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct Tint {
    /// The colour of the room round it, and that of the lamp on it: multipliers a channel.
    pub amb: [f64; 3],
    pub key: [f64; 3],
}

/// What a ray of the winner's star adds to the paper (0 to 255 a channel).
const STAR: [f64; 3] = [46.0, 41.0, 35.0];

/// How high over the counter a thing's light is taken ([`World::tint`]).
const THING_Z: f64 = 30.0;

/// The colour `c` with its brightest pressed together: up to [`KNEE`]'s first number as it is, above it nearing it by the
/// second at the most, its hue kept. So the light on the paper never burns white.
pub(super) fn knee(c: [f64; 3]) -> [f64; 3] {
    let top = c[0].max(c[1]).max(c[2]);
    let (from, room, soft) = KNEE;
    if top <= from {
        return c;
    }
    let k = (from + room * (1.0 - dmath::exp(-(top - from) / soft))) / top;
    c.map(|v| v * k)
}

/// How strong the room's light is in a lights-out's dark `dim` (0 to 1, [`World::dim`]): `1 - 0.72 dim`. The world's
/// ambient, key and side lights take it ([`World::light`]), and so do the shooters' glow and light
/// ([`balls::shooters`]).
pub(crate) fn lamp(dim: f64) -> f64 {
    1.0 - DIM * dim
}

/// How strong the light is on the glass balls in a lights-out's dark `dim` ([`super::world`] dims them), and on what
/// stands on them that is not light itself, a dome's glass and a frozen ball's ice ([`strike::signs`]): `1 - 0.5 dim`.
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

/// How much of the point light `e`'s light reaches the surface point `q` facing `n` (a unit normal): none from four times
/// its reach out.
fn reach(e: &Emitter, q: [f64; 3], n: [f64; 3]) -> f64 {
    let v = sub3(e.at, q);
    let d2 = dot3(v, v).max(1e-12);
    let r2 = d2 / (e.r * e.r);
    let left = 1.0 - r2 / 16.0;
    if left <= 0.0 {
        return 0.0;
    }
    (0.3 + 0.7 * (dot3(n, v) / d2.sqrt()).max(0.0)) / (1.0 + r2) * left * left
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
    /// The cover's relief over the page the frame reads, and its notes that are in the air.
    fields: Fields,
    hops: Hops,
    /// The pixels a ball's mat covers: what is printed there does not show.
    mats: Vec<bool>,
}

impl Unlit {
    /// The page of the world `w` before light: the bare page through its camera ([`super::paper::Paper::view`]),
    /// scorched and torn where the bites reached ([`Settled::scorch`]), with the specials' marks on it
    /// ([`specials::marks`]), what was spilled and struck there and the balls' mats; and the cover's relief at the
    /// frame's time over the page it reads ([`World::seen`]).
    fn new(w: &World) -> Unlit {
        let scene = &w.d.pic.scene;
        let mut paper = w.d.pic.paper.view(w.d.view);
        let page = scene.page.settled(w.d, &w.struck.cold);
        page.scorch(&mut paper);
        specials::marks(&mut paper, w.d, &page, &w.struck.marks);
        scene.spills.soak(&mut paper, w.d, w.now);
        w.struck.paint(&mut paper);
        let mut mats = vec![false; W * H];
        super::way::dots(&mut paper, &mut mats, w.d, w.now, &w.struck.unringed);
        mat::lay(&mut paper, &mut mats, w.d, &w.mats);
        Unlit {
            paper,
            page,
            fields: scene.relief.at(w.d.p, w.seen()),
            hops: Hops::new(w.d, w.now),
            mats,
        }
    }

    /// Whether a ball's mat covers the screen pixel (`sx`, `sy`).
    fn covered(&self, sx: usize, sy: usize) -> bool {
        self.mats[sy * W + sx]
    }

    /// Where the raised ink stands that shows at the page point (`x`, `y`), if any does ([`Hops::ink`]).
    fn inked(&self, x: f64, y: f64) -> Option<(f64, f64)> {
        self.hops.ink(&self.fields, x, y)
    }

    /// The ink's colour before light at the screen pixel (`sx`, `sy`): [`INK_ALB`], singed as far as the bites singed
    /// it there.
    fn ink(&self, sx: usize, sy: usize) -> [f64; 3] {
        let k = self.page.singe(sx, sy);
        std::array::from_fn(|c| INK_ALB[c] + (SINGED_INK[c] - INK_ALB[c]) * k)
    }
}

/// The column (or row) `by` pixels from `s`, on a picture `n` across (or down).
fn moved(s: usize, by: f64, n: usize) -> usize {
    (s as f64 + 0.5 + by).clamp(0.0, n as f64 - 1.0) as usize
}

/// The screen pixel `bx` across and `by` down from (`sx`, `sy`); `None` where that lies outside the picture.
fn from_there(sx: usize, sy: usize, bx: f64, by: f64) -> Option<(usize, usize)> {
    let (x, y) = (sx as f64 + 0.5 + bx, sy as f64 + 0.5 + by);
    ((0.0..W as f64).contains(&x) && (0.0..H as f64).contains(&y)).then_some((x as usize, y as usize))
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

/// The whole number at or under `v`, and how far `v` lies over it (a cast rounds toward 0, and costs a tenth of a
/// `floor`).
fn cell(v: f64) -> (i64, f64) {
    let i = v as i64 - i64::from(v < (v as i64) as f64);
    (i, v - i as f64)
}

/// Smooth value noise at (`x`, `y`) from `seed`, 0..1: the lattice's four values round the point, mixed smoothly.
pub(super) fn vnoise(x: f64, y: f64, seed: u64) -> f64 {
    let ((i, fx), (j, fy)) = (cell(x), cell(y));
    let (ux, uy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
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
