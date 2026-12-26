//! The glass balls: `sprite` and `draw_ball` of `kit/picture.py`.
//!
//! The picture here is the frame's `float32` array, and numpy's dtype rules decide the arithmetic: a `float32`
//! sample times a Python float is a `float32` product (the float is rounded to `float32` first), a `float64`
//! term widens the sum, and storing into the picture rounds back to `float32`.

use std::sync::Arc;

use bf_core::dmath;
use bf_core::py::py_max;

use super::{PictureCtx, bayer};
use crate::camera::{Cam, V3};
use crate::config::{H, W};
use crate::img::Img;
use crate::look::{BallSprite, GlassPx, Tint};
use crate::np;
use crate::scene::{self, R_BALL as R};
use crate::sprite::{self, SpriteKey};
use crate::ui::round_i32;

use super::state::BallState;

impl PictureCtx {
    /// `sprite(k, radius_px, yaw_deg, roll)`: fighter `k`'s instrument for a ball: its look's own sprite, or its
    /// model's, at the radius rounded and held to 12..30 and the yaw rounded to a multiple of 6 degrees. Drawn
    /// once and kept.
    ///
    /// The cache's key is what the sprite is drawn from: the fighter, the radius, the yaw step as it is and the
    /// roll to the bit. Python's key is `<model>_<r>_<yaw % 360>_<int(roll)>` while it draws with `float(yk)`
    /// and `float(roll)`: two rolls with the same whole part (30.2 and 30.9) share one sprite there, the first
    /// asked, and so do yaw steps a full turn apart. Here each is its own sprite, so a frame does not depend on
    /// which was drawn first. The kit's rolls are whole numbers (the view's, and a look's debuff), for which the
    /// two agree.
    pub fn sprite(&self, k: usize, radius_px: f64, yaw_deg: f64, roll: f64) -> Arc<Img<u8>> {
        let key = SpriteKey::for_ball(k, radius_px, yaw_deg, roll);
        self.sprites.get_or_draw(key, || {
            self.looks[k]
                .sprite(key.radius, key.yaw_deg(), key.roll_deg())
                .unwrap_or_else(|| sprite::render_sprite(&self.meshes[k], key.radius, key.yaw_deg(), key.roll_deg()))
        })
    }

    /// Where [`PictureCtx::draw_ball`] draws a ball that neither sinks nor is squashed: its centre on the screen
    /// and its radius in pixels. The bold VS card lands its balls here.
    pub(super) fn ball_on_screen(&self, cam: &Cam, st: &BallState) -> ((f64, f64), f64) {
        let pw = scene::to_world(st.p[0], st.p[1], R + st.lift);
        let pc = cam.to_cam(&[pw])[0];
        (cam.proj(&[pc])[0], R * cam.f / pc[2] * st.scale)
    }

    /// `draw_ball(arr, dep, cam, k, st, t)`: fighter `k`'s glass ball with its instrument inside, into the
    /// `float32` picture and the depth buffer. Returns `(s, rp)`: its centre on the screen and its radius in
    /// pixels.
    ///
    /// The head is here (`ball_under`, the sink, the projection, the squash, `ball_tint`, `ball`); the pixels are
    /// [`paint`]'s, called with [`BoxingGlass`], which calls the looks' pixel hooks in the order they were called
    /// here before.
    pub(super) fn draw_ball(
        &self,
        arr: &mut Img<f32>,
        dep: &mut Img<f32>,
        cam: &Cam,
        k: usize,
        st: &BallState,
        t: f64,
    ) -> ((f64, f64), f64) {
        // (older opt-in ball_under) every look may draw right under the ball, into its own frame array
        for l in &self.looks {
            l.ball_under(self, k, st, t, arr, cam);
        }
        let sink = st.sink;
        let sunk = sink != 0.0;
        // pw = S.to_world(p[0], p[1], (R * (1 - 0.75 * sink) if sink else R) + st['lift'])
        let h = if sunk { R * (1.0 - 0.75 * sink) } else { R };
        let pw = scene::to_world(st.p[0], st.p[1], h + st.lift);
        let pc = cam.to_cam(&[pw])[0];
        let mut s = cam.proj(&[pc])[0];
        let mut rp = R * cam.f / pc[2] * st.scale;
        if sunk {
            rp *= 1.0 - 0.35 * sink;
        }
        // a look may squash or stretch it, about the bottom of the ball
        let sq = st.sx.is_some() || st.sy.is_some();
        let (sx_, sy_) = (st.sx.unwrap_or(1.0), st.sy.unwrap_or(1.0));
        let ri = if sq {
            s = (s.0, s.1 + rp * (1.0 - sy_));
            round_i32(rp * py_max(sx_, sy_))
        } else {
            round_i32(rp)
        };
        if patch(s, ri, W, H).is_none() {
            return (s, rp);
        }
        // its colour, then the looks' tints of it (opt-in `ball_tint`)
        let mut col = self.col[k];
        for l in &self.looks {
            col = l.ball_tint(self, k, st, t, col);
        }
        let glow = st.glow;
        let (_, _, mut roll) = self.view[k];
        // its own glass, then the debuffs: a soured glass, a seasick tilt
        let mut glass = self.looks[k].glass();
        for l in &self.looks {
            (glass, roll) = l.ball(self, k, st, t, glass, roll);
        }
        let ball = GlassBall {
            s,
            rp,
            ri,
            squash: sq.then_some((sx_, sy_)),
            pc_z: pc[2],
            col,
            glass,
            roll,
            glow,
            glow_np: st.glow_np,
            sink,
            air_bias: st.air_bias,
        };
        let squash = ball.squash;
        paint(
            arr,
            dep,
            &ball,
            &mut BoxingGlass {
                p: self,
                k,
                st,
                t,
                squash,
            },
        )
    }
}

/// Boxing's [`GlassHooks`]: fighter `k`'s ball at `t`, every look asked in the order `draw_ball` always asked them.
pub(crate) struct BoxingGlass<'p> {
    pub p: &'p PictureCtx,
    pub k: usize,
    pub st: &'p BallState,
    pub t: f64,
    /// The ball's squash ([`GlassBall::squash`]), for the looks that squeeze their instrument with it.
    pub squash: Option<(f64, f64)>,
}

impl<'p> GlassHooks<'p> for BoxingGlass<'p> {
    fn glass_px(&mut self, px: &GlassPx, inner: &mut [f64; 3]) {
        for l in &self.p.looks {
            l.ball_glass(self.p, self.k, self.st, self.t, px, inner);
        }
    }

    fn sprite(&mut self, rp: f64, roll: f64) -> BallSprite<'p> {
        let (p, k, st, t) = (self.p, self.k, self.st, self.t);
        // the instrument
        let (yc, sw, _) = p.view[k];
        let yaw = yc + sw * dmath::sin(1.25 * st.p[0] + 0.45 * st.p[1]);
        let mut its = match p.looks[k].ball_sprite(p, k, st, t, rp, yaw) {
            Some(o) => o,
            None => BallSprite {
                sprite: p.sprite(k, rp * p.looks[k].sprite_k(), yaw, roll),
                tint: None,
            },
        };
        // (opt-in `squeezes_sprite`) squeezed with the ball
        if let Some((sx, sy)) = self.squash
            && p.looks.iter().any(|l| l.squeezes_sprite(p, k, st, t))
        {
            its.sprite = Arc::new(squeezed(&its.sprite, sx, sy));
        }
        its
    }

    fn lits(&mut self) -> Vec<Tint<'p>> {
        let (p, k, st, t) = (self.p, self.k, self.st, self.t);
        // the looks' changes to it (opt-in `ball_lit`), after the tint
        p.looks.iter().filter_map(|l| l.ball_lit(p, k, st, t)).collect()
    }

    fn after_sprite(&mut self, arr: &mut Img<f32>, s: (f64, f64), rp: f64) {
        let (p, k, st, t) = (self.p, self.k, self.st, self.t);
        // the looks' drawing over the sprite (opt-in `ball_after_sprite`)
        for l in &p.looks {
            l.ball_after_sprite(p, k, st, t, arr, s, rp);
        }
    }
}

/// What Boxing works out about a ball before its pixels (`draw_ball`'s head): its centre on the screen (after a
/// squash), its radius in pixels and the patch's half size, the squash `(sx, sy)` if any, its camera depth, its
/// colour (after the looks' tints), its glass and the instrument's roll (after the looks' debuffs), its glow (and
/// whether that is a numpy scalar, `BallState::glow_np`), its sink and its air bias.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GlassBall {
    pub s: (f64, f64),
    pub rp: f64,
    pub ri: i32,
    pub squash: Option<(f64, f64)>,
    pub pc_z: f64,
    pub col: V3,
    pub glass: V3,
    pub roll: f64,
    pub glow: f64,
    pub glow_np: bool,
    pub sink: f64,
    pub air_bias: f64,
}

/// What [`paint`] asks while it draws a ball, in this order: `glass_px` for every pixel of its inside; `sprite`
/// once; `lits` once, when the sprite is square RGBA and some of it is on the frame; `after_sprite` once (between
/// the instrument and the rim). Boxing's order of its looks' hooks: `ball_glass`; `ball_sprite` (else the cached
/// sprite); `squeezes_sprite`; `ball_lit`; `ball_after_sprite`.
pub(crate) trait GlassHooks<'a> {
    /// A look's change to the inner glass at one pixel of the inside (Boxing: every look's `ball_glass`).
    fn glass_px(&mut self, px: &GlassPx, inner: &mut [f64; 3]);
    /// The instrument for a ball of radius `rp` px and roll `roll`, square RGBA, and its tint (Boxing: the look's
    /// `ball_sprite`, else `PictureCtx::sprite` at `rp * sprite_k` with the yaw wobble).
    fn sprite(&mut self, rp: f64, roll: f64) -> BallSprite<'a>;
    /// Changes to the lit sprite after its tint (Boxing: every look's `ball_lit`).
    fn lits(&mut self) -> Vec<Tint<'a>>;
    /// Drawing over the instrument, before the rim (Boxing: every look's `ball_after_sprite`).
    fn after_sprite(&mut self, arr: &mut Img<f32>, s: (f64, f64), rp: f64);
}

/// The patch a ball of centre `s` and half size `ri` covers: its corner `(x0, y0)` and its part on a `w x h` frame
/// `(xa, ya, xb, yb)`, or `None` when none of it is on the frame.
pub(crate) fn patch(s: (f64, f64), ri: i32, w: usize, h: usize) -> Option<(i32, i32, i32, i32, i32, i32)> {
    let (x0, y0) = (
        round_i32(s.0).wrapping_sub(ri).wrapping_sub(2),
        round_i32(s.1).wrapping_sub(ri).wrapping_sub(2),
    );
    let n = ri.saturating_mul(2).saturating_add(5);
    let (xa, ya) = (x0.max(0), y0.max(0));
    let (xb, yb) = (x0.saturating_add(n).min(w as i32), y0.saturating_add(n).min(h as i32));
    if xb <= xa || yb <= ya {
        return None;
    }
    Some((x0, y0, xa, ya, xb, yb))
}

/// A glass ball's pixels, lifted from `draw_ball` (`kit/picture.py`): the glass cells and their light bands, the
/// instrument sprite lit by `1.06 + 0.3 glow` (`hooks.sprite`, `hooks.lits`, `hooks.after_sprite`), the rim, the dark
/// edge, the highlight and the depth, into the `float32` picture `arr` and the depth buffer `dep` (the same size).
/// Returns `(s, rp)`.
pub(crate) fn paint(
    arr: &mut Img<f32>,
    dep: &mut Img<f32>,
    b: &GlassBall,
    hooks: &mut dyn GlassHooks,
) -> ((f64, f64), f64) {
    let (s, rp, ri) = (b.s, b.rp, b.ri);
    let sink = b.sink;
    let sunk = sink != 0.0;
    let sq = b.squash.is_some();
    let (sx_, sy_) = b.squash.unwrap_or((1.0, 1.0));
    let Some((x0, y0, xa, ya, xb, yb)) = patch(s, ri, arr.w, arr.h) else {
        return (s, rp);
    };
    let (rx, ry) = (if sq { rp * sx_ } else { rp }, if sq { rp * sy_ } else { rp });
    let (col, glow, glass) = (b.col, b.glow, b.glass);
    let tone: [f64; 3] = std::array::from_fn(|c| col[c] * 0.30 + glass[c] * 0.70);
    // (1 - 2.0 / rp) ** 2 and the like: squares are products
    let rim_in = (1.0 - 2.0 / rp) * (1.0 - 2.0 / rp);
    let edge_out = (1.0 + 1.3 / rp) * (1.0 + 1.3 / rp);
    let spec_r = (2.0 / rp) * (2.0 / rp) + 0.014;

    // The masks of the part of the patch that is on the frame, row by row.
    struct Cell {
        x: usize,
        y: usize,
        dx: f64,
        dy: f64,
        d2: f64,
        nz: f64,
        band: f64,
    }
    let mut cells = Vec::with_capacity(((xb - xa) * (yb - ya)) as usize);
    for y in ya..yb {
        for x in xa..xb {
            // dx = (xx + x0 + 0.5 - s[0]) / rp, with xx + x0 the screen column
            let dx = (f64::from(x) + 0.5 - s.0) / rx;
            let dy = (f64::from(y) + 0.5 - s.1) / ry;
            let d2 = dx * dx + dy * dy;
            let nz = np::clip(1.0 - d2, 0.0, 1.0).sqrt();
            // lit from the spot above (the top of the ball)
            let lam = np::clip(-0.25 * dx - 0.55 * dy + nz * 0.6, 0.0, 1.0);
            // BAYER_FULL[:n, :n]: the dither starts at the patch's own corner
            let b = bayer((x - x0) as usize, (y - y0) as usize);
            let band = (lam * 4.0 + b * 0.9).floor() / 4.0;
            cells.push(Cell {
                x: x as usize,
                y: y as usize,
                dx,
                dy,
                d2,
                nz,
                band,
            });
        }
    }
    // the glass: reg[m] = reg[m] * 0.12 + inner[sl][m] * 0.88, the looks' glass first (opt-in `ball_glass`)
    for c in cells.iter().filter(|c| c.d2 <= 1.0) {
        let mut inner: [f64; 3] = std::array::from_fn(|ch| {
            let v = tone[ch] * (0.70 + 0.36 * c.band);
            if sunk { v * (1.0 - 0.72 * sink) } else { v }
        });
        let gp = GlassPx {
            x: c.x,
            y: c.y,
            dx: c.dx,
            dy: c.dy,
            nz: c.nz,
            band: c.band,
        };
        hooks.glass_px(&gp, &mut inner);
        let px = arr.px_mut(c.x, c.y);
        for ch in 0..3 {
            px[ch] = (f64::from(px[ch] * 0.12f32) + inner[ch] * 0.88) as f32;
        }
    }
    // the instrument
    let roll = b.roll;
    let over = hooks.sprite(rp, roll);
    let spr = over.sprite.clone();
    // Python reads the sprite's height for both sides and its fourth channel as the alpha: a sprite that is not
    // square RGBA is a look's bug (numpy would cut it or raise). A debug build stops; a release build draws
    // the ball without it.
    debug_assert!(
        spr.c == 4 && spr.w == spr.h,
        "a ball's sprite is {} x {} with {} channels, not square RGBA",
        spr.w,
        spr.h,
        spr.c
    );
    if spr.c == 4 && spr.w == spr.h {
        let sn = spr.h as i32;
        let (sx0, sy0) = (round_i32(s.0).wrapping_sub(sn / 2), round_i32(s.1).wrapping_sub(sn / 2));
        let (ax0, ay0) = (sx0.max(0), sy0.max(0));
        let (ax1, ay1) = (
            sx0.saturating_add(sn).min(arr.w as i32),
            sy0.saturating_add(sn).min(arr.h as i32),
        );
        if ax1 > ax0 && ay1 > ay0 {
            let (w, h) = ((ax1 - ax0) as usize, (ay1 - ay0) as usize);
            // lit = sub[..., :3].astype(np.float32) * (1.06 + 0.3 * glow)
            let tint = over.tint.as_ref();
            // the looks' changes to it (opt-in `ball_lit`), after the tint
            let lits = hooks.lits();
            // a numpy-scalar glow makes the whole of `lit` float64, the sink's factor too (ruling M3-R37); a
            // tint is written for a float32 picture, so under one the float64 product is rounded to float32 first
            let wide = b.glow_np && tint.is_none() && lits.is_empty();
            let mut lit: Img<f32> = Img::new(w, h, 3);
            for yy in 0..h {
                for xx in 0..w {
                    let src = spr.px((ax0 - sx0) as usize + xx, (ay0 - sy0) as usize + yy);
                    let dst = lit.px_mut(xx, yy);
                    for ch in 0..3 {
                        dst[ch] = if wide {
                            lit_wide(src[ch], glow, sink)
                        } else if b.glow_np {
                            lit_wide(src[ch], glow, 0.0)
                        } else {
                            lit_narrow(src[ch], glow)
                        };
                    }
                }
            }
            if let Some(tint) = tint {
                tint(&mut lit);
            }
            for l in &lits {
                l(&mut lit);
            }
            if sunk && !wide {
                let dark = (1.0 - 0.72 * sink) as f32;
                for v in &mut lit.data {
                    *v *= dark;
                }
            }
            for yy in 0..h {
                for xx in 0..w {
                    if spr.px((ax0 - sx0) as usize + xx, (ay0 - sy0) as usize + yy)[3] > 0 {
                        let dst = arr.px_mut(ax0 as usize + xx, ay0 as usize + yy);
                        for (d, &v) in dst.iter_mut().zip(lit.px(xx, yy)) {
                            *d = np::clip_f32(v, 0.0, 255.0);
                        }
                    }
                }
            }
        }
    }
    // the looks' drawing over the sprite (opt-in `ball_after_sprite`)
    hooks.after_sprite(arr, s, rp);
    // the rim, the dark edge and the highlight
    let rc: [f64; 3] = std::array::from_fn(|ch| {
        let v = col[ch] * (0.9 + 0.5 * glow) + 50.0 * glow;
        np::clip(if sunk { v * (1.0 - 0.5 * sink) } else { v }, 0.0, 255.0)
    });
    for c in cells.iter().filter(|c| c.d2 <= 1.0 && c.d2 > rim_in) {
        let px = arr.px_mut(c.x, c.y);
        for ch in 0..3 {
            px[ch] = rc[ch] as f32;
        }
    }
    let ink = [22.0, 14.0, 30.0];
    for c in cells.iter().filter(|c| c.d2 > 1.0 && c.d2 <= edge_out) {
        let px = arr.px_mut(c.x, c.y);
        for ch in 0..3 {
            px[ch] = (f64::from(px[ch] * 0.2f32) + ink[ch] * 0.8) as f32;
        }
    }
    // an airborne ball is drawn over what it hops past
    let mut pc_z = b.pc_z;
    if b.air_bias != 0.0 {
        pc_z -= b.air_bias;
    }
    for c in &cells {
        let inside = c.d2 <= 1.0;
        if inside && (c.dx + 0.38) * (c.dx + 0.38) + (c.dy + 0.5) * (c.dy + 0.5) < spec_r {
            arr.px_mut(c.x, c.y).copy_from_slice(&[255.0, 252.0, 244.0]);
        }
        if inside || (c.d2 > 1.0 && c.d2 <= edge_out) {
            dep.px_mut(c.x, c.y)[0] = pc_z as f32;
        }
    }
    (s, rp)
}

/// The square sprite `spr` made `sx` times as wide and `sy` times as high about its middle, pixel for pixel.
fn squeezed(spr: &Img<u8>, sx: f64, sy: f64) -> Img<u8> {
    let n = spr.h as f64;
    // (odd as every sprite is, so that its middle stays a pixel)
    let m = ((n * sx.max(sy)).ceil() as usize) | 1;
    let mut out = Img::new(m, m, 4);
    let from = |i: usize, k: f64| ((i as f64 + 0.5 - 0.5 * m as f64) / k.max(1e-3) + 0.5 * n).floor();
    for y in 0..m {
        for x in 0..m {
            let (u, v) = (from(x, sx), from(y, sy));
            if u >= 0.0 && v >= 0.0 && u < n && v < n {
                out.px_mut(x, y).copy_from_slice(spr.px(u as usize, v as usize));
            }
        }
    }
    out
}

/// One sample of `lit = sub[..., :3].astype(np.float32) * (1.06 + 0.3 * glow)` for a Python-float `glow`: numpy keeps
/// the array's `float32`, so the gain is rounded to `float32` and the product is a `float32` one.
fn lit_narrow(src: u8, glow: f64) -> f32 {
    f32::from(src) * (1.06 + 0.3 * glow) as f32
}

/// The same sample for a `glow` that is a numpy `float64` scalar (`BallState::glow_np`, ruling M3-R37): the product
/// is `float64`, so is `lit * (1 - 0.72 * sink)` when the ball is sunk (`sink` not 0), and the value is rounded to
/// `float32` only when it is stored in the frame (`rg[ms] = np.clip(lit[ms], 0, 255)`, clipped again there).
fn lit_wide(src: u8, glow: f64, sink: f64) -> f32 {
    let mut v = f64::from(src) * (1.06 + 0.3 * glow);
    if sink != 0.0 {
        v *= 1.0 - 0.72 * sink;
    }
    v as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    // numpy 2.5.3 on the reference PC: `s = np.arange(256, dtype=np.float32)`; wide is
    // `np.float32((s * (1.06 + 0.3 * np.float64(glow)))[i])`, narrow `(s * float(1.06 + 0.3 * glow))[i]`, as bits;
    // sunk is the wide product times `(1 - 0.72 * 0.4)`; the last is how many of the 256 bytes agree at glow 0.3.
    const WIDE_50: u32 = 0x42540000;
    const NARROW_50: u32 = 0x4253ffff;
    const WIDE_186: u32 = 0x434b0000;
    const NARROW_186: u32 = 0x434affff;
    const WIDE_186_SUNK: u32 = 0x43108937;
    const SAME_AT_03: usize = 256;

    /// The byte the frame holds for a lit sample (`np.clip(arr, 0, 255).astype(np.uint8)`).
    fn byte(v: f32) -> u8 {
        np::clip_f32(v, 0.0, 255.0) as u8
    }

    /// Ruling M3-R37: with a numpy glow of 0.0 (the frame a CLARINET jump lands on) the sprite byte 50 is 53 where the
    /// Python-float rule gives 52, and likewise 100, 150, 200; with a glow of 0.10465939151547463 the byte 186 is
    /// 203, not 202.
    #[test]
    fn a_numpy_glow_lights_the_sprite_in_float64() {
        for (src, narrow, wide) in [(50, 52, 53), (100, 105, 106), (150, 158, 159), (200, 211, 212)] {
            let got = (byte(lit_narrow(src, 0.0)), byte(lit_wide(src, 0.0, 0.0)));
            assert_eq!(got, (narrow, wide), "{src}");
        }
        let g = 0.10465939151547463;
        assert_eq!((byte(lit_narrow(186, g)), byte(lit_wide(186, g, 0.0))), (202, 203));
        // the float32 values themselves, as numpy stores them
        assert_eq!(lit_wide(50, 0.0, 0.0).to_bits(), WIDE_50);
        assert_eq!(lit_narrow(50, 0.0).to_bits(), NARROW_50);
        assert_eq!(lit_wide(186, g, 0.0).to_bits(), WIDE_186);
        assert_eq!(lit_narrow(186, g).to_bits(), NARROW_186);
        assert_eq!(lit_wide(186, g, 0.4).to_bits(), WIDE_186_SUNK);
        // the two rules differ only next to a whole number
        let same = (0..=255u8)
            .filter(|&s| byte(lit_narrow(s, 0.3)) == byte(lit_wide(s, 0.3, 0.0)))
            .count();
        assert_eq!(same, SAME_AT_03);
    }
}
