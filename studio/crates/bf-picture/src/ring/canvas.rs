//! The two per-pixel passes of `kit/picture.py`'s `render` and what stands on them: the arena floor, the ring's
//! skirt, the canvas (the spot with real shadows, the corner lights, the looks' decals), `canvas_shadows`, and
//! the posts and ropes that are drawn as lit faces and lines.

use std::sync::OnceLock;

use bf_core::dmath;
use bf_core::py;

use super::state::BallState;
use super::{PictureCtx, bayer};
use crate::camera::{Cam, V3};
use crate::config::{H, W};
use crate::img::Img;
use crate::lighting::{Lights, shade};
use crate::look::{CanvasCtx, FrameCtx};
use crate::np;
use crate::raster::Frame;
use crate::scene::{self, AP, ARENA_FLOOR, CORNERS, FLOOR_Y, POST_H, R_BALL as R, ROPE_COL, ROPE_Y, canvas_albedo};
use crate::shadows::{MaskGrid, proj_point};
use crate::v3;

/// `YY_, XX_ = np.mgrid[0:H, 0:W].astype(np.float64)`: every pixel's column and row, row by row.
fn pixels() -> &'static (Vec<f64>, Vec<f64>) {
    static PX: OnceLock<(Vec<f64>, Vec<f64>)> = OnceLock::new();
    PX.get_or_init(|| {
        let (mut xs, mut ys) = (Vec::with_capacity(W * H), Vec::with_capacity(W * H));
        for y in 0..H {
            for x in 0..W {
                xs.push(x as f64);
                ys.push(y as f64);
            }
        }
        (xs, ys)
    })
}

/// The floor the fighters' effects were made on, at ring-frame `(sx, sz)`: the original arena's canvas, apron and
/// edge without its faint marks. In an arena the effects' light is reflected as this floor reflected it.
pub(super) fn fx_albedo(sx: f64, sz: f64) -> V3 {
    let m = sx.abs().max(sz.abs());
    if m > AP - 0.08 {
        [224.0, 214.0, 236.0]
    } else if m > scene::A {
        scene::CANVAS_RIM
    } else {
        scene::CANVAS
    }
}

/// One canvas pixel in a venue, for a look that paints a colour onto the floor by scaling its light
/// (`light *= colour / CANVAS_RIM`, which only shows `colour` on the original canvas): [`PictureCtx::floor_paint`].
#[derive(Clone, Copy, Debug)]
pub struct FloorPaint {
    /// The venue's albedo here.
    alb: V3,
    /// What the canvas pass scales added light by here ([`fx_gain`]).
    k: V3,
}

impl FloorPaint {
    /// The light factor that shows `colour` (an albedo, 0-255) at this pixel, whatever the venue's floor.
    pub fn mul(&self, colour: V3) -> V3 {
        std::array::from_fn(|ch| ((colour[ch] - self.alb[ch] + self.k[ch]) / self.k[ch].max(1.0)).max(0.0))
    }
}

/// What a venue's canvas scales the effects' light by, where its albedo is `alb` and the original canvas's (with the
/// looks' own albedo) `fx`: in each channel the brighter of the two, so the effects' light shows at least as it did
/// on the original canvas, in its own colour, on any floor (a violet light on green turf stays violet), and what they
/// darken darkens at least as much (down to black on a dark floor).
pub(super) fn fx_gain(alb: V3, fx: V3) -> V3 {
    std::array::from_fn(|ch| alb[ch].max(fx[ch]))
}

/// How much brighter (luma) `col` is than `base`.
fn luma_up(col: V3, base: V3) -> f32 {
    let d = 0.299 * (col[0] - base[0]) + 0.587 * (col[1] - base[1]) + 0.114 * (col[2] - base[2]);
    d.max(0.0) as f32
}

/// `CANVAS_GRID = MaskGrid((-5.4, 5.4, -5.4, 5.4, 0.03))`.
pub(super) fn canvas_grid() -> MaskGrid {
    MaskGrid::new([-5.4, 5.4, -5.4, 5.4, 0.03])
}

/// `STATIC_CASTERS`: a thin upright quad at each corner post.
pub(super) fn static_casters() -> Vec<[V3; 4]> {
    CORNERS
        .iter()
        .map(|c| {
            let w = scene::to_world(c[0], c[1], 0.0);
            [
                [w[0] + -0.09, w[1] + 0.0, w[2] + 0.0],
                [w[0] + 0.09, w[1] + 0.0, w[2] + 0.0],
                [w[0] + 0.09, w[1] + POST_H, w[2] + 0.0],
                [w[0] + -0.09, w[1] + POST_H, w[2] + 0.0],
            ]
        })
        .collect()
}

/// `np.linspace(0, 2 * math.pi, n + 1)[:-1]`: `n` angles round the circle.
pub(super) fn circle_angles(n: usize) -> Vec<f64> {
    let step = (2.0 * dmath::PI - 0.0) / n as f64;
    (0..n).map(|k| k as f64 * step + 0.0).collect()
}

impl PictureCtx {
    /// The arena's own canvas colour around ring-frame `(sx, sz)` (the mean of nine samples `r` apart), for an
    /// effect that shows a piece of the floor (a slab, a hole's wall, a sheet laid on it). `None` in the original
    /// arena, where the effect keeps its own colour (`scene::CANVAS` and the like), so its frames stay the same.
    /// Never assume the violet canvas in a venue: every arena has its own floor.
    pub fn venue_floor(&self, sx: f64, sz: f64, r: f64, t: f64) -> Option<V3> {
        let v = self.venue.as_ref()?;
        let mut c = [0.0; 3];
        for i in -1..=1 {
            for j in -1..=1 {
                let a = v.canvas(sx + r * i as f64, sz + r * j as f64, t);
                (0..3).for_each(|ch| c[ch] += a[ch] / 9.0);
            }
        }
        Some(c)
    }

    /// In a venue, how to paint a colour onto the canvas at ring-frame `(sx, sz)` by scaling its light: see
    /// [`FloorPaint::mul`]. `None` in the original arena, where `colour / CANVAS_RIM` (or `/ CANVAS`) is right.
    pub fn floor_paint(&self, sx: f64, sz: f64, t: f64) -> Option<FloorPaint> {
        let v = self.venue.as_ref()?;
        let alb = v.canvas(sx, sz, t);
        let fx = fx_albedo(sx, sz);
        Some(FloorPaint {
            alb,
            k: fx_gain(alb, fx),
        })
    }

    /// How dark the arena's own floor is, for an effect that is dark itself (black water, a dark mallet): where
    /// this is over 0 the floor swallows it, so it needs a light edge, or light of its own, by that much. 1 on a
    /// near-black floor (the Neon Grid's, the Rock Festival's, the Main Event's in black and gold), 0 on the
    /// others and in the original arena, so its frames stay the same.
    pub fn dark_floor(&self) -> f64 {
        self.venue.as_ref().map_or(0.0, |v| v.dark)
    }

    /// Whether the arena's own floor is a pale one, for an effect that is pale itself (gold lines, chalk): it needs
    /// dark ink there. The Fiesta Plaza's, the Friday Night Lights', the Colosseum's, the Ice Rink's and the Main
    /// Event's in classic boxing; never the original arena's.
    pub fn pale_floor(&self) -> bool {
        self.venue.as_ref().is_some_and(|v| v.pale)
    }

    /// The arena floor, per pixel: the spill under the ring and the corner lights, dithered in steps of 6. Fills
    /// the `float32` picture and the depth buffer (`arr[:] = ...`, `depth[:] = dd`).
    pub(super) fn floor(&self, cam: &Cam, l: &Lights, arr: &mut Img<f32>, depth: &mut Img<f32>, t: f64) {
        let (xs, ys) = pixels();
        let (gx, gz, dd) = cam.ground_hit(xs, ys, FLOOR_Y);
        if self.own_hall() {
            // the hall is laid over the floor: only how far away it is counts
            for (d, v) in depth.data.iter_mut().zip(&dd) {
                *d = *v as f32;
            }
            return;
        }
        for i in 0..W * H {
            let (x, z) = (gx[i], gz[i]);
            let rr = np::hypot(x, z);
            // I = [0.20, 0.18, 0.26] + (np.exp(-np.maximum(rr - 4.6, 0) / 3.0) * 0.55) * [1.0, 0.95, 1.05]
            let e = dmath::exp(-np::maximum(rr - 4.6, 0.0) / 3.0) * 0.55;
            let mut light = [0.0 + 0.20 + e * 1.0, 0.0 + 0.18 + e * 0.95, 0.0 + 0.26 + e * 1.05];
            let ven = self.venue.as_ref().map(|v| {
                let fa = v.pal.floor_amb;
                let k = v.pal.floor_spill / 0.55;
                light = [fa[0] + e * k, fa[1] + e * 0.95 * k, fa[2] + e * 1.05 * k];
                v.floor(x, z, t, self.show.grid.beat)
            });
            for (lp, lc, r_) in &l.points {
                let h = lp[1] - FLOOR_Y;
                let dist = ((lp[0] - x) * (lp[0] - x) + h * h + (lp[2] - z) * (lp[2] - z)).sqrt();
                let q = dist / (r_ * 1.8);
                let w = h / dist / (1.0 + q * q);
                for c in 0..3 {
                    light[c] += w * lc[c] * 0.9;
                }
            }
            // alb = S.ARENA_FLOOR * (1 + 0.06 * ((np.floor(X * 1.2) + np.floor(Z * 1.2)) % 2))
            let check = 1.0 + 0.06 * py::fmod_py((x * 1.2).floor() + (z * 1.2).floor(), 2.0);
            let b = bayer(i % W, i / W);
            for c in 0..3 {
                // arr[:] = np.floor(alb * I / 6 + BAYER_FULL[..., None]) * 6
                let v = match &ven {
                    Some((alb, emit)) => alb[c] * light[c] + emit[c],
                    None => ARENA_FLOOR[c] * check * light[c],
                };
                arr.data[i * 3 + c] = ((v / 6.0 + b).floor() * 6.0) as f32;
            }
            depth.data[i] = dd[i] as f32;
        }
    }

    /// The ring's skirt: the faces that look at the camera, shaded and drawn.
    pub(super) fn skirt(&self, fr: &mut Frame, cam: &Cam, l: &Lights) {
        for f in &self.scene.skirt_faces {
            let ctr = v3::mean(&f.q);
            if v3::dot(f.n, v3::sub(cam.pos, ctr)) > 0.0 {
                let cc = shade(l, &[f.n], &[ctr], &[f.col], None, 0.3, 0.0, 5.0)[0];
                fr.poly(cam, &f.q, cc, true);
            }
        }
    }

    /// `draw_post(name)`: the faces of a corner post that look at the camera.
    /// (bold hit effects, F25) a shaken post is drawn off its place, its shading as at rest.
    pub(super) fn draw_post(&self, fr: &mut Frame, cam: &Cam, l: &Lights, corner: usize, t: f64) {
        let shift = if self.arena_fx.on {
            self.arena_fx.post_shift(corner, t)
        } else {
            [0.0; 3]
        };
        if let Some(e) = &self.entrance {
            return e.post(fr, cam, corner, shift);
        }
        if let Some(r) = &self.remaster {
            return r.post(fr, cam, corner, shift);
        }
        for f in &self.scene.posts[corner] {
            let ctr = v3::mean(&f.q);
            if v3::dot(f.n, v3::sub(cam.pos, ctr)) > 0.0 {
                let cc = shade(l, &[f.n], &[ctr], &[f.col], None, 0.6, 0.0, 5.0)[0];
                if shift == [0.0; 3] {
                    fr.poly(cam, &f.q, cc, true);
                } else {
                    let q: Vec<V3> =
                        f.q.iter()
                            .map(|c| [c[0] + shift[0], c[1] + shift[1], c[2] + shift[2]])
                            .collect();
                    fr.poly(cam, &q, cc, true);
                }
            }
        }
    }

    /// `draw_rope_side(s)`: the three ropes of side `s`; the middle one in its fighter's colour.
    pub(super) fn draw_rope_side(&self, fr: &mut Frame, cam: &Cam, l: &Lights, t: f64, s: usize) {
        if self.venue.is_some() && self.venue_rope_side(fr, cam, l, t, s) {
            return;
        }
        // np.array([[0, 1.0, 0.3]]) / np.linalg.norm([0, 1, 0.3])
        let up = [0.0, 1.0, 0.3];
        let nrm = v3::div(up, v3::norm(up));
        for (j, &y) in ROPE_Y.iter().enumerate() {
            let pts = self.rope_points(s, y, t, 15);
            let base = if j != 1 {
                ROPE_COL[j]
            } else {
                self.col[if s == 0 || s == 3 { 0 } else { 1 }].map(|c| c * 0.92)
            };
            let c = shade(l, &[nrm], &[v3::mean(&pts)], &[base], None, 0.5, 0.0, 5.0)[0];
            fr.line(cam, &pts, c, 2);
        }
    }

    /// `canvas_shadows(F, spot)`: the shadow mask on the canvas, cast from the spot by the posts, the ropes,
    /// the balls and the looks' casters, blurred by 0.7 px.
    pub(super) fn canvas_shadows(&self, f: &FrameCtx<'_>, spot: V3) -> Img<f32> {
        let mut polys: Vec<Vec<(f64, f64)>> = Vec::new();
        for q in &self.static_casters {
            polys.push(proj_point(q, spot, 0.93));
        }
        for s in 0..4 {
            for y in ROPE_Y {
                let p = self.rope_points(s, y, f.t, 5);
                for ab in p.windows(2) {
                    let (a, b) = (ab[0], ab[1]);
                    let q = [
                        [a[0] + 0.0, a[1] + -0.02, a[2] + 0.0],
                        [b[0] + 0.0, b[1] + -0.02, b[2] + 0.0],
                        [b[0] + 0.0, b[1] + 0.02, b[2] + 0.0],
                        [a[0] + 0.0, a[1] + 0.02, a[2] + 0.0],
                    ];
                    polys.push(proj_point(&q, spot, 0.93));
                }
            }
        }
        let angles = circle_angles(12);
        for (k, st) in f.fs.iter().enumerate() {
            if !st.vis || st.scale < 0.3 {
                continue;
            }
            let pw = scene::to_world(st.p[0], st.p[1], R);
            // a lifted ball's shadow falls further off
            let hy = R + st.lift;
            let circ: Vec<V3> = angles
                .iter()
                .map(|&u| {
                    [
                        pw[0] + R * st.scale * dmath::cos(u),
                        hy,
                        pw[2] + R * st.scale * dmath::sin(u),
                    ]
                })
                .collect();
            if !self
                .looks
                .iter()
                .any(|l| l.shadeless(self, k, st) || l.shadow_off(self, k, f.t))
            {
                polys.push(proj_point(&circ, spot, 0.93));
            }
            polys.extend(self.looks[k].shadows(self, st, spot));
        }
        for l in &self.looks {
            polys.extend(l.shadows_free(self, f, spot));
        }
        // (Pillow raises for a polygon of fewer than two points; such a caster is left out)
        polys.retain(|q| q.len() >= 2);
        self.canvas_grid.raster(&polys, 0.7)
    }

    /// The canvas, per pixel: the albedo with its fading marks, the spot's cone with the shadow mask, the corner
    /// lights and the flares, then the looks' decals, dithered in steps of 5. Writes the canvas's pixels into the
    /// `float32` picture and the depth buffer.
    pub(super) fn canvas(
        &self,
        f: &FrameCtx<'_>,
        fs: &[BallState; 2],
        axis: V3,
        arr: &mut Img<f32>,
        depth: &mut Img<f32>,
        fx: Option<&mut super::floor_fx::FloorFx<'_>>,
    ) {
        let (cam, l, t, spot) = (f.cam, f.l, f.t, f.spot);
        let (px, py_) = pixels();
        let (gx, gz, dc) = cam.ground_hit(px, py_, 0.0);
        // on = (np.abs(sx) <= S.AP) & (np.abs(sz) <= S.AP); ys, xs = np.nonzero(on)
        let (mut ys, mut xs, mut xp, mut zp, mut sxp, mut szp) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for i in 0..W * H {
            let (sx, sz) = scene::to_ring(gx[i], gz[i]);
            if sx.abs() <= AP && sz.abs() <= AP {
                ys.push(i / W);
                xs.push(i % W);
                xp.push(gx[i]);
                zp.push(gz[i]);
                sxp.push(sx);
                szp.push(sz);
            }
        }
        if xs.is_empty() {
            return;
        }
        let n = xs.len();
        let c = CanvasCtx {
            t,
            i: f.i,
            in_fight: f.in_fight,
            fs,
            sxp: &sxp,
            szp: &szp,
            ys: &ys,
            xs: &xs,
        };
        let mut alb: Vec<V3> = match (&self.entrance, &self.remaster, &self.venue) {
            (Some(e), ..) => (0..n).map(|j| e.canvas(sxp[j], szp[j])).collect(),
            (_, Some(r), _) => (0..n).map(|j| r.canvas(sxp[j], szp[j])).collect(),
            (.., Some(v)) => (0..n).map(|j| v.canvas(sxp[j], szp[j], t)).collect(),
            _ => (0..n).map(|j| canvas_albedo(sxp[j], szp[j])).collect(),
        };
        // (an arena) the floor the effects were made on, for their light: see `venue_fx` below
        let mut alb_fx: Option<Vec<V3>> = fx.as_ref().map(|_| (0..n).map(|j| fx_albedo(sxp[j], szp[j])).collect());
        // the looks' albedo (opt-in `canvas_albedo`)
        for (k, look) in self.looks.iter().enumerate() {
            if !self.fx_muted[k] {
                look.canvas_albedo(self, &mut alb, &c);
                if let Some(a) = alb_fx.as_mut() {
                    look.canvas_albedo(self, a, &c);
                }
            }
        }
        let dither: Vec<f64> = (0..n).map(|j| bayer(xs[j], ys[j])).collect();
        // fading marks
        self.fx.mk.apply(&mut alb, &sxp, &szp, self.fx_clock(t), Some(&dither));
        if let Some(a) = alb_fx.as_mut() {
            self.fx.mk.apply(a, &sxp, &szp, self.fx_clock(t), Some(&dither));
        }
        let sh = self.canvas_grid.sample(&self.canvas_shadows(f, spot), &xp, &zp);
        let (cos0, cos1) = scene::spot_cos();
        let light_of = |l: &Lights| -> Vec<V3> {
            let amb = l.amb.map(|c| c * 0.75);
            let mut ic: Vec<V3> = Vec::with_capacity(n);
            for j in 0..n {
                // v = [Xp - spot[0], -spot[1], Zp - spot[2]]
                let v = [xp[j] - spot[0], -spot[1] * 1.0, zp[j] - spot[2]];
                let dist = v3::norm(v);
                let cosang = v3::dot(v, axis) / dist;
                let cone = np::clip((cosang - cos0) / (cos1 - cos0), 0.0, 1.0);
                let lam = spot[1] / dist;
                // (1 - 0.85 * sh): sh is float32, and so is this
                let open = f64::from(1.0f32 - 0.85f32 * sh[j]);
                let k = open * cone * lam * 0.86;
                let mut light = [amb[0] + k * 1.0, amb[1] + k * 0.98, amb[2] + k * 0.95];
                for (lp, lc, r_) in &l.points {
                    let dl =
                        ((lp[0] - xp[j]) * (lp[0] - xp[j]) + lp[1] * lp[1] + (lp[2] - zp[j]) * (lp[2] - zp[j])).sqrt();
                    let q = dl / r_;
                    let w = lp[1] / dl / (1.0 + q * q);
                    for c in 0..3 {
                        light[c] += w * lc[c] * 0.8;
                    }
                }
                ic.push(light);
            }
            ic
        };
        let mut ic = light_of(l);
        // (an arena) the light without the fighters' effects: the arena's own lights only
        let ic_base: Option<Vec<V3>> = fx.as_ref().map(|x| light_of(x.base));
        // decals: each fighter's canvas light, the rings (in the run's order), then after-decals (darkening)
        let on = |k: usize| !self.fx_muted[k];
        for (k, look) in self.looks.iter().enumerate() {
            if on(k) {
                look.canvas_first(self, &mut ic, &c);
            }
        }
        for (k, look) in self.looks.iter().enumerate() {
            if on(k) {
                look.canvas(self, &mut ic, &c);
            }
        }
        if f.in_fight {
            for w in self.run.waves(f.i) {
                if on(w.owner) {
                    self.looks[w.owner].canvas_wave(self, &mut ic, &c, w);
                }
            }
        }
        for (k, look) in self.looks.iter().enumerate() {
            if on(k) {
                look.canvas_after(self, &mut ic, &c);
            }
        }
        // col = alb * Ic, then the looks' paint over the lit canvas (opt-in `canvas_paint`)
        let mut col: Vec<V3> = (0..n)
            .map(|j| std::array::from_fn(|ch| alb[j][ch] * ic[j][ch]))
            .collect();
        // (an arena) the canvas without the effects, to measure what they add
        let mut col_base: Option<Vec<V3>> = None;
        if let (Some(base), Some(a_fx)) = (&ic_base, &alb_fx) {
            // `venue_fx`: the effects' light falls on the floor at least as brightly as it fell on the original
            // canvas they were made on ([`fx_gain`]): on a dark floor (the Neon Grid's) it would vanish. What they
            // darken (a dimmed ring, a scorch, the house lights down) darkens it at least as much, down to black:
            // a share of a dark floor's own dark would not show.
            let mut cb = Vec::with_capacity(n);
            for j in 0..n {
                cb.push(std::array::from_fn(|ch| alb[j][ch] * base[j][ch]));
                let gain = fx_gain(alb[j], a_fx[j]);
                for ch in 0..3 {
                    let d = ic[j][ch] - base[j][ch];
                    col[j][ch] = (alb[j][ch] * base[j][ch] + gain[ch] * d).max(0.0);
                }
            }
            col_base = Some(cb);
        }
        if self.venue.is_some() {
            for j in 0..n {
                let e = self.venue_canvas_add(sxp[j], szp[j], t, alb[j], fs);
                for ch in 0..3 {
                    col[j][ch] += e[ch];
                }
                if let Some(cb) = col_base.as_mut() {
                    for ch in 0..3 {
                        cb[j][ch] += e[ch];
                    }
                }
            }
        }
        for (k, look) in self.looks.iter().enumerate() {
            if on(k) {
                look.canvas_paint(self, &mut col, &ic, &c);
            }
        }
        let hidden = (0..2).any(|k| on(k) && self.looks[k].canvas_hidden(self, &c));
        if let (Some(x), Some(cb)) = (fx, &col_base) {
            for j in 0..n {
                let i = ys[j] * W + xs[j];
                x.floor[i] = !hidden;
                x.light[i] += luma_up(col[j], cb[j]);
            }
        }
        for j in 0..n {
            let at = arr.at(xs[j], ys[j]);
            for (ch, &v) in col[j].iter().enumerate() {
                // arr[ys, xs] = np.floor(col / 5 + BAYER_FULL[ys, xs, None]) * 5
                arr.data[at + ch] = ((v / 5.0 + dither[j]).floor() * 5.0) as f32;
            }
            depth.data[ys[j] * W + xs[j]] = dc[ys[j] * W + xs[j]] as f32;
        }
    }
}
