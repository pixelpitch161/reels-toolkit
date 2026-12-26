//! The glass balls: [`BallArt`] (once per video), [`Ball`] (each frame), [`BallOn`] (on a finished picture:
//! [`Kit::ball_on`]), and how the kit draws one: Boxing's own
//! ball pixels (`ring::ball::paint`, lifted from `PictureCtx::draw_ball`) at the scene's centre, radius and depth,
//! with a depth test against what the frame already holds.
//!
//! **Shaded as Boxing shades it, placed by the scene.** Boxing's ball is drawn in screen space for its portrait
//! camera (pitch 58, yaw 0): the glass's light bands come from a fixed light direction on the screen (the spot
//! above and behind, `-0.25 dx - 0.55 dy + 0.6 nz`), the highlight sits up and to the left, and the instrument is a
//! sprite drawn by its own sprite camera (`sprite::render_sprite`). None of it reads the scene's camera: the scene
//! gives only the ball's screen centre, its radius in pixels and its camera depth. So the kit calls the same
//! `paint` with those three from any view (Boxing's, a straight-down [`Kit::ortho_view`], a front-on stage) and a
//! ball looks as it does in Boxing's ring: the highlight never moves to the middle and the instrument is never
//! seen from above.

use std::cell::Cell;

use bf_core::{dmath, py};

use super::{Kit, View};
use crate::camera::V3;
use crate::config::{H, W};
use crate::img::{Img, Rgb8};
use crate::look::{BallSprite, DrawnBall, GlassPx, Look, Tint};
use crate::np;
use crate::raster::Frame;
use crate::ring::ball::{GlassBall, GlassHooks, paint, patch};
use crate::scene::{self, R_BALL};
use crate::sprite::{self, Mesh, SpriteKey};
use crate::ui::round_i32;

/// How much nearer than a ball's sphere a pixel the frame already holds must be to stay in front of it, as a part
/// of the sphere's depth (so a ball resting on a surface keeps its bottom edge).
const TIE: f64 = 1e-5;

/// One fighter's glass ball, as Boxing draws it: its look (only the look's fixed answers are read: `glass`,
/// `sprite_k`, `sprite`; never a per-frame hook), its model, its colours and its roster view.
pub struct BallArt {
    pub look: Box<dyn Look>,
    pub mesh: Mesh,
    pub color: [u8; 3],
    pub dark: [u8; 3],
    /// (yaw centre, yaw swing, roll) in degrees: the roster's `view`.
    pub view: (f64, f64, f64),
}

impl BallArt {
    /// Its colour times a tint.
    fn tinted(&self, tint: Option<[f64; 3]>) -> V3 {
        std::array::from_fn(|c| f64::from(self.color[c]) * tint.map_or(1.0, |t| t[c]))
    }
}

/// A ball this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Ball {
    /// Which `BallArt` (index into `Kit::new`'s `balls`; a ball whose art is not there is not drawn, and is counted
    /// in `Drawn::report`'s `missing_art`).
    pub art: usize,
    /// Its centre, floor point (x, y, h of the centre). Anywhere: over the floor, off it, below it.
    pub at: (f64, f64, f64),
    /// Drawn size times this (Boxing's `scale`: the pop-in, the shrink).
    pub scale: f64,
    /// Boxing's `glow` (0 at rest; lights the instrument and the rim, and files a glow).
    pub glow: f64,
    /// The instrument's yaw in degrees; `None`: Boxing's wobble from the position (the art's yaw centre plus its
    /// swing times `sin(1.25 sx + 0.45 sz)` of the ball's world point in Boxing's ring axes, `scene::to_ring`).
    pub yaw: Option<f64>,
    /// Added to that yaw: the instrument turned about its upright, degrees.
    pub yaw_by: f64,
    /// Added to the art's roll (a tilt).
    pub roll: f64,
    /// Boxing's `sink` (0..1: sinks by 0.75 sink radii, shrinks by 0.35 sink, darkens).
    pub sink: f64,
    /// Squash and stretch about its bottom (Boxing's `sx`, `sy`), or `None`.
    pub squash: Option<(f64, f64)>,
    /// A tint over its colour (multiplier), or `None`: as a Boxing look's `ball_tint`, it colours the glass and
    /// the rim.
    pub tint: Option<[f64; 3]>,
    /// Casts the spot's shadow on the surfaces under it (Boxing's 12-point circle round its radius at its centre's
    /// height; at a scale of 0.3 or more, as Boxing's), softer the higher it floats.
    pub shadow: bool,
    /// A soft contact shadow on the surface under it, fading as it rises (`KitOptions::contact_fade`).
    pub contact: bool,
    pub visible: bool,
    /// Only its glass, with nothing in it.
    pub empty: bool,
}

impl Ball {
    /// A visible ball of art `art` at `at`: scale 1, glow 0, shadow and contact shadow on.
    pub fn new(art: usize, at: (f64, f64, f64)) -> Ball {
        Ball {
            art,
            at,
            scale: 1.0,
            glow: 0.0,
            yaw: None,
            yaw_by: 0.0,
            roll: 0.0,
            sink: 0.0,
            squash: None,
            tint: None,
            shadow: true,
            contact: true,
            visible: true,
            empty: false,
        }
    }
}

/// How a ball on a finished picture is drawn ([`Kit::ball_on`]).
#[derive(Clone, Debug, PartialEq)]
pub struct BallOn {
    /// As [`Ball::glow`]: lights the instrument and the rim (the soft glow round a ball in the world is the post
    /// chain's; `text::glow_add` adds one here).
    pub glow: f64,
    /// The instrument's yaw in degrees; `None`: the art's own centre yaw, no wobble (there is no floor position).
    pub yaw: Option<f64>,
    /// Added to the art's roll (a tilt).
    pub roll: f64,
    /// A tint over its colour (multiplier), or `None`, as [`Ball::tint`].
    pub tint: Option<[f64; 3]>,
    /// How much of the ball shows over the picture: 1 all of it, 0 nothing (held to 0..1; not a number is 0).
    pub alpha: f64,
    /// Only its glass, with nothing in it.
    pub empty: bool,
    /// Its instrument grows with it past [`KitOptions::sprite_max`](super::KitOptions::sprite_max), as far as a sprite can
    /// be drawn.
    pub big: bool,
}

impl Default for BallOn {
    /// A ball at rest: glow 0, the art's own centre yaw and roll, no tint, solid.
    fn default() -> BallOn {
        BallOn {
            glow: 0.0,
            yaw: None,
            roll: 0.0,
            tint: None,
            alpha: 1.0,
            empty: false,
            big: false,
        }
    }
}

/// The kit's [`GlassHooks`]: no look's per-frame hook is asked (the glass and the lit sprite stay as `paint` makes
/// them); the instrument is the art's sprite from the kit's cache under [`Kit::sprite_key`].
struct KitGlass<'k> {
    kit: &'k Kit,
    art: usize,
    yaw: f64,
    /// 2 when the ball is drawn at twice its size (supersampled), else 1.
    ss: u32,
    held: Held,
}

/// What a ball holds: its instrument as big as the kit's options let it be, or nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Held {
    #[default]
    Instrument,
    /// As big as a sprite can be.
    Big,
    Nothing,
}

/// A sprite of nothing.
fn nothing() -> std::sync::Arc<Img<u8>> {
    std::sync::Arc::new(Img::new(1, 1, 4))
}

impl<'k> GlassHooks<'k> for KitGlass<'k> {
    fn glass_px(&mut self, _px: &GlassPx, _inner: &mut [f64; 3]) {}

    /// The art's sprite for a ball drawn `rp` px in radius on the picture `paint` draws on. Supersampled (`ss` 2),
    /// that is the sprite at twice the 1x key's radius, unless the look caps its sprite's size (TRUMPET's at 19 px)
    /// and returns one smaller than that asked: then the 1x sprite with each pixel doubled
    /// ([`doubled`]), so after the box filter the instrument shows at the size the 1x path shows it, not at half
    /// its cap.
    fn sprite(&mut self, rp: f64, roll: f64) -> BallSprite<'k> {
        let r1 = rp / f64::from(self.ss);
        let key = match self.held {
            Held::Instrument => self.kit.sprite_key(self.art, r1, self.yaw, roll, self.ss),
            Held::Big => self.kit.big_key(self.art, r1, self.yaw, roll, self.ss),
            Held::Nothing => {
                return BallSprite {
                    sprite: nothing(),
                    tint: None,
                };
            }
        };
        let sprite = self.kit.art_sprite(key);
        if self.ss == 2 && capped(&sprite, key.radius) {
            let key1 = self.kit.sprite_key(self.art, r1, self.yaw, roll, 1);
            let one = self.kit.art_sprite(key1);
            let sprite = self.kit.doubled.get_or_draw(key1, || doubled(&one));
            return BallSprite { sprite, tint: None };
        }
        BallSprite { sprite, tint: None }
    }

    fn lits(&mut self) -> Vec<Tint<'k>> {
        Vec::new()
    }

    fn after_sprite(&mut self, _arr: &mut Img<f32>, _s: (f64, f64), _rp: f64) {}
}

impl KitGlass<'_> {
    /// The side, in pixels of the picture `paint` draws on, of the instrument sprite `paint` will ask for
    /// (`GlassHooks::sprite` at `rp` and `roll`: the same key, so the same cached sprite).
    fn sprite_side(&mut self, rp: f64, roll: f64) -> i32 {
        let spr = self.sprite(rp, roll).sprite;
        if spr.c == 4 && spr.w == spr.h { spr.h as i32 } else { 0 }
    }
}

/// The half-side a Boxing sprite shows: every sprite is `2 half + 7` px square (`sprite::render_sprite` and its
/// padded and pitched forms); 0 for a sprite `paint` would not draw (not square RGBA).
fn sprite_half(spr: &Img<u8>) -> usize {
    if spr.c == 4 && spr.w == spr.h {
        spr.w.saturating_sub(7) / 2
    } else {
        0
    }
}

/// Whether a look capped the sprite `spr` it gave when asked for radius `asked`: it shows a smaller half-side
/// ([`sprite_half`]) than asked (TRUMPET's look gives 19 at most; a padded sprite shows more than asked).
fn capped(spr: &Img<u8>, asked: u32) -> bool {
    let h = sprite_half(spr);
    h > 0 && h < asked as usize
}

/// Sprite `one` at twice its size, each pixel as 2 x 2, with one clear row and column after it so its side stays
/// odd and `paint` centres it on the ball as it centres a sprite drawn at that size (`round(s) - side / 2`).
fn doubled(one: &Img<u8>) -> Img<u8> {
    let n = 2 * one.w + 1;
    let mut out: Img<u8> = Img::new(n, n, 4);
    for y in 0..2 * one.h {
        for x in 0..2 * one.w {
            out.px_mut(x, y).copy_from_slice(one.px(x / 2, y / 2));
        }
    }
    out
}

impl Kit {
    /// Art `art`'s instrument sprite under `key` from the kit's cache: the look's own sprite, else its model's
    /// (Boxing's `PictureCtx::sprite`).
    fn art_sprite(&self, key: SpriteKey) -> std::sync::Arc<Img<u8>> {
        let art = &self.balls[key.fighter];
        self.sprites.get_or_draw(key, || {
            art.look
                .sprite(key.radius, key.yaw_deg(), key.roll_deg())
                .unwrap_or_else(|| sprite::render_sprite(&art.mesh, key.radius, key.yaw_deg(), key.roll_deg()))
        })
    }

    /// The sprite key of art `art`'s instrument in a ball drawn `rp` px in radius on the frame: Boxing's
    /// `PictureCtx::sprite` key (the radius `rp * sprite_k` rounded half to even, the yaw rounded half to even to a
    /// whole number of 6-degree steps, the roll as it is), with the radius held to `sprite_min..=sprite_max`
    /// instead of Boxing's 12..30, then times `ss` (2 for a ball drawn at twice its size) and held to what
    /// `sprite::render_sprite` can draw.
    pub(super) fn sprite_key(&self, art: usize, rp: f64, yaw: f64, roll: f64, ss: u32) -> SpriteKey {
        let (lo, hi) = (
            f64::from(self.options().sprite_min),
            f64::from(self.options().sprite_max),
        );
        let r = py::round_half_even(rp * self.balls[art].look.sprite_k())
            .min(hi)
            .max(lo);
        let r = ((r as u32).max(1) * ss).min(sprite::MAX_RADIUS);
        let yaw_step = py::round_half_even(yaw / f64::from(SpriteKey::YAW_STEP_DEG));
        SpriteKey::new(art, r, yaw_step as i32, roll)
    }

    /// [`Kit::sprite_key`], but the instrument may be as big as a sprite can be drawn.
    fn big_key(&self, art: usize, rp: f64, yaw: f64, roll: f64, ss: u32) -> SpriteKey {
        let r = py::round_half_even(rp * self.balls[art].look.sprite_k()).clamp(1.0, f64::from(sprite::MAX_RADIUS));
        let yaw_step = py::round_half_even(yaw / f64::from(SpriteKey::YAW_STEP_DEG));
        SpriteKey::new(art, (r as u32 * ss).min(sprite::MAX_RADIUS), yaw_step as i32, roll)
    }

    /// Art `art`'s instrument alone, as it stands in a ball `rp` pixels in radius, at `yaw` degrees and `roll` more than
    /// its own (a square picture, its middle the ball's); `None` for an art that is not the kit's.
    pub fn instrument(&self, art: usize, rp: f64, yaw: f64, roll: f64) -> Option<std::sync::Arc<Img<u8>>> {
        let a = self.balls.get(art).filter(|_| rp.is_finite() && rp > 0.0)?;
        Some(self.art_sprite(self.big_key(art, rp, yaw, a.view.2 + roll, 1)))
    }

    /// The yaw at which art `art`'s instrument stands in a ball whose middle is at `at`, degrees ([`Ball::yaw`]).
    pub fn yaw_at(&self, art: usize, at: (f64, f64, f64)) -> f64 {
        let Some(a) = self.balls.get(art) else { return 0.0 };
        let (yc, sw, _) = a.view;
        let w = self.floor().to_world(at.0, at.1, at.2);
        let p = scene::to_ring(w[0], w[2]);
        yc + sw * dmath::sin(1.25 * p.0 + 0.45 * p.1)
    }

    /// Ball `k` of the shot drawn into the frame with the depth test, and where it was drawn; `None` when it is not
    /// drawn (not visible, its scale under 0.05 as Boxing's painter skips it, no such art, behind the camera, off
    /// the screen).
    ///
    /// The head follows `PictureCtx::draw_ball`'s: the centre lowered by `0.75 sink` radii; its screen point and
    /// camera depth from the view ([`View::to_screen`], [`View::depth`]); the radius `R_BALL x screen px per world
    /// unit x scale` (Boxing's `R * cam.f / pc_z * scale`), shrunk by `0.35 sink`; the squash about the bottom; the
    /// colour times the tint; the art's glass and roll. Then [`Kit::paint_glass`].
    pub(super) fn draw_ball(&self, fr: &mut Frame, view: &View, k: usize, ball: &Ball) -> Option<DrawnBall> {
        // `if not st['vis'] or st['scale'] < 0.05: continue`, as Boxing's painter (`ring::frame::render`)
        if !ball.visible || ball.scale < 0.05 {
            return None;
        }
        let art = self.balls.get(ball.art)?;
        let floor = view.floor();
        let (x, y, h) = ball.at;
        let sink = ball.sink;
        let sunk = sink != 0.0;
        // pw = S.to_world(p[0], p[1], R * (1 - 0.75 * sink) if sink else R): the centre lowered by 0.75 sink radii
        let h = if sunk {
            h - 0.75 * sink * (R_BALL / floor.scale())
        } else {
            h
        };
        let pc_z = view.depth(x, y, h);
        // behind the camera, or not a number
        if pc_z.partial_cmp(&view.near()) != Some(std::cmp::Ordering::Greater) {
            return None;
        }
        let mut s = view.to_screen(x, y, h);
        let mut rp = R_BALL * view.px_per_world(pc_z) * ball.scale;
        // the sphere the depth test meets: the drawn ball's, shrunk with it by the sink
        let mut sphere_r = R_BALL * ball.scale;
        if sunk {
            rp *= 1.0 - 0.35 * sink;
            sphere_r *= 1.0 - 0.35 * sink;
        }
        if !(rp.is_finite() && rp > 0.0 && s.0.is_finite() && s.1.is_finite()) {
            return None;
        }
        // a squash or a stretch about the bottom of the ball
        let ri = match ball.squash {
            Some((sx_, sy_)) => {
                s = (s.0, s.1 + rp * (1.0 - sy_));
                round_i32(rp * sx_.max(sy_))
            }
            None => round_i32(rp),
        };
        patch(s, ri, W, H)?;
        let col = art.tinted(ball.tint);
        let yaw = ball.yaw.unwrap_or_else(|| {
            let (yc, sw, _) = art.view;
            let w = floor.to_world(x, y, h);
            let p = scene::to_ring(w[0], w[2]);
            yc + sw * dmath::sin(1.25 * p.0 + 0.45 * p.1)
        });
        let yaw = yaw + ball.yaw_by;
        let gb = GlassBall {
            s,
            rp,
            ri,
            squash: ball.squash,
            pc_z,
            col,
            glass: art.look.glass(),
            roll: art.view.2 + ball.roll,
            glow: ball.glow,
            glow_np: false,
            sink,
            air_bias: 0.0,
        };
        let held = if ball.empty { Held::Nothing } else { Held::Instrument };
        self.paint_held(fr, ball.art, &gb, yaw, sphere_r, held);
        Some(DrawnBall { k, s, rp })
    }

    /// Draws ball `art` at screen point `at`, `r` px in radius, on a finished picture: a HUD token, a card's fighter, a
    /// ball flying off a card. Shaded exactly as [`Kit::draw`] shades a ball (glass, rim, highlight, instrument, colour
    /// design: the same [`Kit::paint_glass`]); no shadow, no depth, no post chain. Any radius from 2 to
    /// [`KitOptions::sprite_max`](super::KitOptions::sprite_max) (past it the glass grows and the instrument does not;
    /// nor does it past a look's own cap, TRUMPET's at 19 px, here or in the world);
    /// supersampled under `supersample_below`. Cut by the picture's edge, whatever the picture's size.
    ///
    /// Draws nothing for an art that is not the kit's, a radius that is not above 0 or a point or radius that is not
    /// finite, as `text`'s helpers.
    pub fn ball_on(&self, img: &mut Rgb8, art: usize, at: (f64, f64), r: f64, look: &BallOn) {
        let Some(a) = self.balls.get(art) else {
            return;
        };
        let alpha = super::text::unit(look.alpha);
        if alpha == 0.0 || !(r.is_finite() && r > 0.0 && at.0.is_finite() && at.1.is_finite()) {
            return;
        }
        let ri = round_i32(r);
        if patch(at, ri, img.w, img.h).is_none() {
            return;
        }
        let under = (alpha < 1.0).then(|| img.clone());
        let gb = GlassBall {
            s: at,
            rp: r,
            ri,
            squash: None,
            pc_z: 0.0,
            col: a.tinted(look.tint),
            glass: a.look.glass(),
            roll: a.view.2 + look.roll,
            glow: look.glow,
            glow_np: false,
            sink: 0.0,
            air_bias: 0.0,
        };
        // the picture as a frame with everything on it infinitely far, so the depth test hides none of the ball
        let (w, h) = (img.w, img.h);
        let mut fr = Frame {
            pil: std::mem::replace(img, Img::new(0, 0, 3)),
            dep: Img::filled(w, h, &[f32::INFINITY]),
            glows: Vec::new(),
        };
        let held = match (look.empty, look.big) {
            (true, _) => Held::Nothing,
            (_, true) => Held::Big,
            _ => Held::Instrument,
        };
        self.paint_held(&mut fr, art, &gb, look.yaw.unwrap_or(a.view.0), 0.0, held);
        *img = fr.pil;
        // the ball mixed over what was there; a byte it left alone stays as it is
        if let Some(under) = under {
            for (p, &u) in img.data.iter_mut().zip(&under.data) {
                if *p != u {
                    *p = np::f64_to_u8(f64::from(u) * (1.0 - alpha) + f64::from(*p) * alpha);
                }
            }
        }
    }

    /// Art `art`'s ball, its head worked out (`gb`, the instrument's `yaw`), painted into the frame by
    /// `ring::ball::paint` with the kit's hooks, at twice the size and box-filtered down when its radius is under
    /// `KitOptions::supersample_below`, with the depth test.
    ///
    /// **The depth test:** before `paint`, the pixels the ball can touch (its patch, and the instrument sprite's
    /// square where it reaches past the patch) are kept with their depth; after it, every one of them whose kept
    /// depth is nearer than the ball's sphere there (`pc_z - sphere_r nz`, `nz` the sphere's depth at the pixel in
    /// radii of the drawn, squashed outline, 0 off the disc) by more than [`TIE`] of it is put back. `sphere_r` is
    /// the drawn ball's radius in world units (shrunk by the sink; a squash shapes only its outline). A ball behind a
    /// stage's front, under a floor or behind a wall is hidden where they cover it, its instrument too. Boxing's own
    /// balls never go through this.
    ///
    /// Only the pixels the ball can touch go to `float32` and back (`Frame::array` and `Frame::set_array` on that
    /// part of the frame): `paint` reads and writes no others, so the bytes are those of the whole frame's round
    /// trip, without its cost for every ball.
    #[cfg(test)]
    pub(super) fn paint_glass(&self, fr: &mut Frame, art: usize, gb: &GlassBall, yaw: f64, sphere_r: f64) {
        self.paint_held(fr, art, gb, yaw, sphere_r, Held::Instrument);
    }

    /// The same with something else in the ball, or nothing.
    fn paint_held(&self, fr: &mut Frame, art: usize, gb: &GlassBall, yaw: f64, sphere_r: f64, held: Held) {
        let ss = if gb.rp < self.options().supersample_below { 2 } else { 1 };
        let mut hooks = KitGlass {
            kit: self,
            art,
            yaw,
            ss,
            held,
        };
        let (w, h) = (fr.pil.w, fr.pil.h);
        let sn = if ss == 2 {
            twice_side(&mut hooks, gb)
        } else {
            hooks.sprite_side(gb.rp, gb.roll)
        };
        let Some((xa, ya, xb, yb)) = reach(gb.s, gb.ri, sn, w, h) else {
            return;
        };
        // the frame's part the ball can touch, as `float32` (the rest of the scratch pictures is not read)
        // (kept from ball to ball: clearing two whole pictures for each costs more than the ball)
        let (mut arr, mut dep) = SCRATCH.replace((EMPTY, EMPTY));
        if (arr.w, arr.h) != (w, h) {
            (arr, dep) = (Img::new(w, h, 3), Img::new(w, h, 1));
        }
        for y in ya..yb {
            let (i0, i1) = (y * w + xa, y * w + xb);
            for (a, &p) in arr.data[i0 * 3..i1 * 3].iter_mut().zip(&fr.pil.data[i0 * 3..i1 * 3]) {
                *a = f32::from(p);
            }
            dep.data[i0..i1].copy_from_slice(&fr.dep.data[i0..i1]);
        }
        if ss == 2 {
            twice(&mut arr, &mut dep, gb, sphere_r, &mut hooks);
        } else {
            depth_tested(&mut arr, &mut dep, gb, sphere_r, &mut hooks);
        }
        // back to bytes as `Frame::set_array` (`np.clip(arr, 0, 255).astype(np.uint8)`)
        for y in ya..yb {
            let (i0, i1) = (y * w + xa, y * w + xb);
            for (p, &a) in fr.pil.data[i0 * 3..i1 * 3].iter_mut().zip(&arr.data[i0 * 3..i1 * 3]) {
                *p = np::clip_u8(f64::from(a));
            }
            fr.dep.data[i0..i1].copy_from_slice(&dep.data[i0..i1]);
        }
        SCRATCH.set((arr, dep));
    }
}

thread_local! {
    /// The scratch picture and depth [`Kit::paint_glass`] works on: what a ball left there no other reads, for each fills
    /// the part it touches first.
    static SCRATCH: Cell<(Img<f32>, Img<f32>)> = const { Cell::new((EMPTY, EMPTY)) };
}

/// No picture.
const EMPTY: Img<f32> = Img {
    w: 0,
    h: 0,
    c: 0,
    data: Vec::new(),
};

/// The pixels a ball can touch on a `w x h` picture, as `(xa, ya, xb, yb)`: its patch (`ring::ball::patch`) and the
/// square of its instrument sprite of side `sn` where `paint` puts it (`round(s) - sn / 2`), together, cut to the
/// picture; `None` when none of it is on it.
fn reach(s: (f64, f64), ri: i32, sn: i32, w: usize, h: usize) -> Option<(usize, usize, usize, usize)> {
    let (_, _, xa, ya, xb, yb) = patch(s, ri, w, h)?;
    let (sx0, sy0) = (round_i32(s.0).wrapping_sub(sn / 2), round_i32(s.1).wrapping_sub(sn / 2));
    let (sx1, sy1) = (
        sx0.saturating_add(sn).min(w as i32),
        sy0.saturating_add(sn).min(h as i32),
    );
    let (sx0, sy0) = (sx0.max(0), sy0.max(0));
    let (xa, ya, xb, yb) = if sn > 0 && sx1 > sx0 && sy1 > sy0 {
        (xa.min(sx0), ya.min(sy0), xb.max(sx1), yb.max(sy1))
    } else {
        (xa, ya, xb, yb)
    };
    Some((xa as usize, ya as usize, xb as usize, yb as usize))
}

/// A small ball drawn at twice its size and box-filtered down: the frame's pixels it can touch (its patch and its
/// instrument's square) are copied into a scratch picture twice as large (each pixel as 2 x 2), the ball painted
/// there (centre, radius and patch doubled; the sprite at twice its key's radius, or the 1x sprite doubled when the
/// look caps it: [`KitGlass::sprite`]) with the depth test, and each of
/// those frame pixels set to the mean of its 2 x 2 (its depth the nearest of them). Pixels the ball does not touch
/// come back as they were.
fn twice(arr: &mut Img<f32>, dep: &mut Img<f32>, gb: &GlassBall, sphere_r: f64, hooks: &mut KitGlass<'_>) {
    let rp2 = gb.rp * 2.0;
    let sn = twice_side(hooks, gb);
    let Some((xa, ya, xb, yb)) = reach(gb.s, gb.ri, sn, arr.w, arr.h) else {
        return;
    };
    let (w2, h2) = (2 * (xb - xa), 2 * (yb - ya));
    let mut a2: Img<f32> = Img::new(w2, h2, 3);
    let mut d2: Img<f32> = Img::new(w2, h2, 1);
    for y in 0..h2 {
        for x in 0..w2 {
            let (fx, fy) = (xa + x / 2, ya + y / 2);
            a2.px_mut(x, y).copy_from_slice(arr.px(fx, fy));
            d2.px_mut(x, y)[0] = dep.px(fx, fy)[0];
        }
    }
    let ri2 = match gb.squash {
        Some((sx_, sy_)) => round_i32(rp2 * sx_.max(sy_)),
        None => round_i32(rp2),
    };
    let g2 = GlassBall {
        s: ((gb.s.0 - xa as f64) * 2.0, (gb.s.1 - ya as f64) * 2.0),
        rp: rp2,
        ri: ri2,
        ..gb.clone()
    };
    depth_tested(&mut a2, &mut d2, &g2, sphere_r, hooks);
    for y in ya..yb {
        for x in xa..xb {
            let (x2, y2) = (2 * (x - xa), 2 * (y - ya));
            let quad = [(x2, y2), (x2 + 1, y2), (x2, y2 + 1), (x2 + 1, y2 + 1)];
            let px = arr.px_mut(x, y);
            for (c, v) in px.iter_mut().enumerate() {
                let sum: f64 = quad.iter().map(|&(qx, qy)| f64::from(a2.px(qx, qy)[c])).sum();
                *v = (sum / 4.0) as f32;
            }
            dep.px_mut(x, y)[0] = quad
                .iter()
                .map(|&(qx, qy)| d2.px(qx, qy)[0])
                .fold(f32::INFINITY, f32::min);
        }
    }
}

/// The side of a frame square sure to hold a supersampled ball's instrument: the sprite's side in scratch pixels
/// (at twice the radius), half of it, and a pixel each way.
fn twice_side(hooks: &mut KitGlass<'_>, gb: &GlassBall) -> i32 {
    let sn2 = hooks.sprite_side(gb.rp * 2.0, gb.roll);
    if sn2 > 0 { sn2 / 2 + 4 } else { 0 }
}

/// `paint` with the depth test (see [`Kit::paint_glass`]), on a picture and a depth buffer of the same size.
fn depth_tested(arr: &mut Img<f32>, dep: &mut Img<f32>, gb: &GlassBall, sphere_r: f64, hooks: &mut KitGlass<'_>) {
    let sn = hooks.sprite_side(gb.rp, gb.roll);
    let Some((xa, ya, xb, yb)) = reach(gb.s, gb.ri, sn, arr.w, arr.h) else {
        return;
    };
    let mut kept: Vec<([f32; 3], f32)> = Vec::with_capacity((xb - xa) * (yb - ya));
    for y in ya..yb {
        for x in xa..xb {
            let c = arr.px(x, y);
            kept.push(([c[0], c[1], c[2]], dep.px(x, y)[0]));
        }
    }
    paint(arr, dep, gb, hooks);
    let (sx_, sy_) = gb.squash.unwrap_or((1.0, 1.0));
    let (rx, ry) = (gb.rp * sx_, gb.rp * sy_);
    let mut kept = kept.into_iter();
    for y in ya..yb {
        for x in xa..xb {
            let Some((c, d)) = kept.next() else { return };
            let dx = (x as f64 + 0.5 - gb.s.0) / rx;
            let dy = (y as f64 + 0.5 - gb.s.1) / ry;
            let nz = np::clip(1.0 - (dx * dx + dy * dy), 0.0, 1.0).sqrt();
            let sphere = gb.pc_z - sphere_r * nz;
            if f64::from(d) < sphere - TIE * sphere.abs() {
                arr.px_mut(x, y).copy_from_slice(&c);
                dep.px_mut(x, y)[0] = d;
            }
        }
    }
}
