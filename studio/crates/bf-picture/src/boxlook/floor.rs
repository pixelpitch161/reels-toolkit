//! The floor in the world and one frame's camera: [`FloorSpec`], [`Floor`], [`View`], [`Eye`] (the camera without the
//! balls), [`Kit::view`], [`Kit::ortho_view`] and [`Kit::zoom_to_fit`].

use bf_core::dmath;

use super::{Kit, KitError, KitOptions};
use crate::camera::{Cam, NEAR, V3};
use crate::config::{H, W};
use crate::scene::R_BALL;
use crate::v3;

/// The floor: its size, and the ball radius that fixes its scale.
#[derive(Clone, Debug, PartialEq)]
pub struct FloorSpec {
    /// Width (x) and depth (y) in floor units, both > 0.
    pub size: (f64, f64),
    /// A ball's radius in floor units: the world scale is `scene::R_BALL / ball_r`.
    pub ball_r: f64,
}

/// The floor in the world: centred on the world's origin, square to the screen, its top at world `y = 0`, floor x
/// along world x and floor y (toward the camera) along world z, scaled so a ball of [`FloorSpec::ball_r`] is
/// Boxing's ball ([`R_BALL`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floor {
    size: (f64, f64),
    scale: f64,
}

impl Floor {
    /// The floor of a checked spec (see [`Eye::new`]).
    pub(super) fn new(spec: &FloorSpec) -> Floor {
        Floor {
            size: spec.size,
            scale: R_BALL / spec.ball_r,
        }
    }

    /// A floor point in the world.
    pub fn to_world(&self, x: f64, y: f64, h: f64) -> V3 {
        let s = self.scale;
        [(x - self.size.0 / 2.0) * s, h * s, (y - self.size.1 / 2.0) * s]
    }

    /// A world point as a floor point (x, y, h).
    pub fn from_world(&self, w: V3) -> (f64, f64, f64) {
        let s = self.scale;
        (w[0] / s + self.size.0 / 2.0, w[2] / s + self.size.1 / 2.0, w[1] / s)
    }

    /// Whether (x, y) is on the floor's rectangle.
    pub fn contains(&self, x: f64, y: f64) -> bool {
        (0.0..=self.size.0).contains(&x) && (0.0..=self.size.1).contains(&y)
    }

    /// World units per floor unit.
    pub fn scale(&self) -> f64 {
        self.scale
    }

    /// Width and depth in floor units.
    pub fn size(&self) -> (f64, f64) {
        self.size
    }
}

/// How far above an ortho view's camera its stand-in perspective camera for Boxing's effects stands, world units
/// ([`View::fx_cam`]).
const STAND_IN: f64 = 10_000.0;

/// One frame's camera: Boxing's perspective [`Cam`] looking at a floor point ([`Kit::view`]), or a straight-down
/// orthographic camera ([`Kit::ortho_view`]).
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    /// The camera. For an ortho view its fields hold the ortho camera: `pos` over the centre at the camera's
    /// height, `m` the rows right (world +x), up (world -z) and forward (straight down), `f` the screen pixels per
    /// world unit, `cx` and `cy` the screen point of the centre (with the shake).
    cam: Cam,
    /// For an ortho view: its screen pixels per floor unit, its optical centre's row and its shake.
    ortho: Option<Ortho>,
    floor: Floor,
    center: (f64, f64),
    zoom: f64,
}

/// An ortho view's mapping: `z` screen pixels per floor unit, the centre's screen row `sy`, the shake.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Ortho {
    z: f64,
    sy: f64,
    shake: (f64, f64),
}

impl View {
    /// The screen point of floor point (x, y, h), unrounded (`Cam::wp`; for an ortho view
    /// `((x - cx) z + 180, (y - cy) z + sy)` plus the shake).
    pub fn to_screen(&self, x: f64, y: f64, h: f64) -> (f64, f64) {
        match self.ortho {
            Some(o) => (
                (x - self.center.0) * o.z + W as f64 / 2.0 + o.shake.0,
                (y - self.center.1) * o.z + o.sy + o.shake.1,
            ),
            None => self.cam.wp(&[self.floor.to_world(x, y, h)])[0],
        }
    }

    /// Many at once (one `Cam::wp` call).
    pub fn to_screen_all(&self, pts: &[(f64, f64, f64)]) -> Vec<(f64, f64)> {
        if self.ortho.is_some() {
            return pts.iter().map(|&(x, y, h)| self.to_screen(x, y, h)).collect();
        }
        let w: Vec<V3> = pts.iter().map(|&(x, y, h)| self.floor.to_world(x, y, h)).collect();
        self.cam.wp(&w)
    }

    /// The camera depth of a floor point (`Cam::depth`; for an ortho view the camera's height minus the point's):
    /// larger is further.
    pub fn depth(&self, x: f64, y: f64, h: f64) -> f64 {
        self.world_depth(self.floor.to_world(x, y, h))
    }

    /// Screen pixels per floor unit at a point.
    pub fn px_per_unit(&self, x: f64, y: f64, h: f64) -> f64 {
        match self.ortho {
            Some(o) => o.z,
            None => self.cam.f / self.depth(x, y, h) * self.floor.scale,
        }
    }

    /// The floor point under a screen pixel on the plane of height `h` (`Cam::ground_hit`'s ray), or `None` where
    /// the pixel's ray does not reach the plane in front of the camera (above the horizon, or a plane above the
    /// camera). An ortho view's rays go straight down: they always hit.
    pub fn to_plane(&self, sx: f64, sy: f64, h: f64) -> Option<(f64, f64)> {
        if let Some(o) = self.ortho {
            let x = (sx - W as f64 / 2.0 - o.shake.0) / o.z + self.center.0;
            let y = (sy - o.sy - o.shake.1) / o.z + self.center.1;
            return Some((x, y));
        }
        let (o, dw) = self.rays(&[sx], &[sy])[0];
        let (w, _) = plane_hit(o, dw, h * self.floor.scale, self.cam.near)?;
        let (x, y, _) = self.floor.from_world(w);
        Some((x, y))
    }

    /// The floor point the camera looks at.
    pub fn center(&self) -> (f64, f64) {
        self.center
    }

    /// Its zoom: 1 is Boxing's framing; for an ortho view, its screen pixels per floor unit.
    pub fn zoom(&self) -> f64 {
        self.zoom
    }

    /// The ray through screen pixel (sx, sy): its world origin and unit direction (the camera's position and the
    /// pixel's direction; for an ortho view the point over the pixel at the camera's height, straight down).
    pub fn ray(&self, sx: f64, sy: f64) -> (V3, V3) {
        let (o, d) = self.rays(&[sx], &[sy])[0];
        (o, v3::div(d, v3::norm(d)))
    }

    /// The perspective camera, for Boxing's own world-point helpers (`bold::*`, `fx::*`, `raster::Frame`); `None`
    /// for an ortho view (use [`View::to_screen`] and [`View::px_per_unit`] there).
    pub fn cam(&self) -> Option<&Cam> {
        self.ortho.is_none().then_some(&self.cam)
    }

    /// Whether this is an ortho view ([`Kit::ortho_view`]).
    pub fn is_ortho(&self) -> bool {
        self.ortho.is_some()
    }

    /// The floor's mapping.
    pub fn floor(&self) -> &Floor {
        &self.floor
    }

    // ---- the kit's own per-view answers: Boxing's `Cam` arithmetic for a perspective view, to the bit

    /// The near plane.
    pub(super) fn near(&self) -> f64 {
        self.cam.near
    }

    /// The unit vector from the scene toward the camera (`cam.view`; straight up for an ortho view).
    pub(super) fn toward_eye(&self) -> V3 {
        self.cam.view()
    }

    /// The direction from world point `p` toward the camera, not unit (`cam.pos - p`; straight up for an ortho
    /// view): a face looks at the camera when its normal has a positive dot with it.
    pub(super) fn toward(&self, p: V3) -> V3 {
        match self.ortho {
            Some(_) => self.cam.view(),
            None => v3::sub(self.cam.pos, p),
        }
    }

    /// World points into camera space (`Cam::to_cam`): x right, y up, z forward (the depth).
    pub(super) fn to_cam(&self, p: &[V3]) -> Vec<V3> {
        self.cam.to_cam(p)
    }

    /// Camera-space points onto the screen (`Cam::proj`; for an ortho view `(cx + f x, cy - f y)`).
    pub(super) fn proj(&self, pc: &[V3]) -> Vec<(f64, f64)> {
        match self.ortho {
            Some(_) => pc
                .iter()
                .map(|p| (self.cam.cx + self.cam.f * p[0], self.cam.cy - self.cam.f * p[1]))
                .collect(),
            None => self.cam.proj(pc),
        }
    }

    /// World points onto the screen (`Cam::wp`).
    pub(super) fn wp(&self, p: &[V3]) -> Vec<(f64, f64)> {
        self.proj(&self.to_cam(p))
    }

    /// The camera depth of a world point (`cam.depth(&[p])[0]`).
    pub(super) fn world_depth(&self, p: V3) -> f64 {
        self.cam.depth(&[p])[0]
    }

    /// The view through which whatever rests on the floor is seen as if it had moved: turned by `r` (rows; the world's axes:
    /// to the right, up, toward the camera) about floor point `about`, and then moved by `by` (floor units). Its depths are
    /// those of the moved things before this view, so both can be drawn into one frame.
    pub fn moved(&self, r: &[V3; 3], about: (f64, f64, f64), by: (f64, f64, f64)) -> View {
        // a point p goes to r (p - c) + c + t: before the camera (m, pos) that is p before (m r, c - r' (c + t - pos))
        let zero = self.floor.to_world(0.0, 0.0, 0.0);
        let c = self.floor.to_world(about.0, about.1, about.2);
        let t = v3::sub(self.floor.to_world(by.0, by.1, by.2), zero);
        let to = v3::sub(v3::add(c, t), self.cam.pos);
        let back: V3 = std::array::from_fn(|j| (0..3).map(|i| r[i][j] * to[i]).sum());
        let mut view = self.clone();
        view.cam.pos = v3::sub(c, back);
        for (row, own) in view.cam.m.iter_mut().zip(&self.cam.m) {
            *row = std::array::from_fn(|j| (0..3).map(|k| own[k] * r[k][j]).sum());
        }
        view
    }

    /// Screen pixels per world unit at camera depth `z` (`cam.f / z`; the ortho view's scale at any depth).
    pub(super) fn px_per_world(&self, z: f64) -> f64 {
        match self.ortho {
            Some(_) => self.cam.f,
            None => self.cam.f / z,
        }
    }

    /// The rays through pixels: each one's world origin and direction, the direction scaled so its camera-z
    /// component is 1, so a hit's ray parameter is its camera depth (`Cam::pixel_rays` from the camera's position;
    /// for an ortho view parallel rays straight down from the camera's height).
    pub(super) fn rays(&self, xs: &[f64], ys: &[f64]) -> Vec<(V3, V3)> {
        match self.ortho {
            Some(_) => {
                let c = &self.cam;
                let (right, up, fwd) = (c.m[0], c.m[1], c.m[2]);
                xs.iter()
                    .zip(ys)
                    .map(|(&x, &y)| {
                        let (u, v) = ((x - c.cx) / c.f, -(y - c.cy) / c.f);
                        let o = std::array::from_fn(|i| c.pos[i] + u * right[i] + v * up[i]);
                        (o, fwd)
                    })
                    .collect()
            }
            None => {
                let pos = self.cam.pos;
                self.cam.pixel_rays(xs, ys).into_iter().map(|d| (pos, d)).collect()
            }
        }
    }

    /// The camera depth where the ray through pixel (px, py) meets a plane whose normal in camera axes is `nc` and
    /// for which `dot(n, ctr - pos) = k` (the solids' per-pixel depth): `k / dot(nc, r)` for the perspective ray
    /// `r = [(px - cx) / f, -(py - cy) / f, 1]`; for an ortho view the parallel ray from the pixel's origin.
    pub(super) fn plane_depth(&self, nc: V3, k: f64, px: f64, py: f64) -> f64 {
        let c = &self.cam;
        match self.ortho {
            Some(_) => {
                let (u, v) = ((px - c.cx) / c.f, -(py - c.cy) / c.f);
                (k - nc[0] * u - nc[1] * v) / nc[2]
            }
            None => {
                let r = [(px - c.cx) / c.f, -(py - c.cy) / c.f, 1.0];
                k / v3::dot(nc, r)
            }
        }
    }

    /// The point the camera's depth and planes are measured from (`cam.pos`; for an ortho view the point over
    /// the centre at the camera's height).
    pub(super) fn eye(&self) -> V3 {
        self.cam.pos
    }

    /// The camera's axes: right, up, forward (`cam.m`).
    pub(super) fn axes(&self) -> [V3; 3] {
        self.cam.m
    }

    /// A perspective camera for Boxing's effects that need one (`Particles::draw`, `Bursts::draw`): the view's own;
    /// for an ortho view, the same camera raised [`STAND_IN`] world units with its focal length scaled so the floor's
    /// top (world height 0) maps exactly as the ortho view maps it. A point `y` world units over the floor's top lands
    /// `y / (STAND_IN + top - y)` of its distance from the centre too far out (about 0.02 px at the screen's edge a
    /// world unit up), and a particle's size is the ortho view's to the same part.
    pub(super) fn fx_cam(&self) -> Cam {
        let mut cam = self.cam.clone();
        if self.ortho.is_some() {
            cam.pos[1] += STAND_IN;
            cam.f *= cam.pos[1];
        }
        cam
    }
}

/// Where a pixel ray from `o` along `dw` (its camera-z component 1, from [`View::rays`]) meets the world plane
/// `y = y0`: the world point and the camera depth, or `None` when the ray does not reach it in front of the
/// near plane. As `Cam::ground_hit`, but a ray that does not point toward the plane misses instead of hitting far
/// away.
pub(super) fn plane_hit(o: V3, dw: V3, y0: f64, near: f64) -> Option<(V3, f64)> {
    let t = (y0 - o[1]) / dw[1];
    (t.is_finite() && t > near).then(|| ([o[0] + t * dw[0], y0, o[2] + t * dw[2]], t))
}

/// `math.radians(x)` as `camera.rs` has it.
fn radians(x: f64) -> f64 {
    x * (dmath::PI / 180.0)
}

/// The camera without the balls, so a game can plan and test its camera before it has any art: a floor and the kit's
/// options. A [`Kit`] holds one ([`Kit::eye`]) and its views come from it, so an `Eye` of the same floor and options
/// gives the same [`View`]s, bit for bit.
#[derive(Clone, Debug, PartialEq)]
pub struct Eye {
    floor: Floor,
    pub(super) opts: KitOptions,
}

impl Eye {
    /// The camera over a floor; [`KitError::Floor`] when a size or the ball's radius is not a finite number above 0.
    pub fn new(floor: FloorSpec, opts: KitOptions) -> Result<Eye, KitError> {
        let ok = |v: f64| v.is_finite() && v > 0.0;
        if !ok(floor.size.0) || !ok(floor.size.1) {
            return Err(KitError::Floor(format!(
                "size {:?} is not two numbers above 0",
                floor.size
            )));
        }
        if !ok(floor.ball_r) {
            return Err(KitError::Floor(format!(
                "ball radius {} is not a number above 0",
                floor.ball_r
            )));
        }
        Ok(Eye {
            floor: Floor::new(&floor),
            opts,
        })
    }

    /// The floor's mapping.
    pub fn floor(&self) -> &Floor {
        &self.floor
    }

    /// The camera looking at floor point `center` with `zoom` (distance `dist1 / zoom`; 1 is Boxing's framing),
    /// moved by `shake` screen pixels (`fx::Shake::offset(t)`, as Boxing's camera shakes), yawed by `yaw` degrees
    /// (0: square on).
    ///
    /// Boxing's `PictureCtx::camera`: `Cam::new(target, dist, yaw, pitch, fov, Some(sy), 0.0, NEAR)` with the
    /// target `aim_h` over the floor point, then the shake added to the optical centre.
    pub fn view(&self, center: (f64, f64), zoom: f64, yaw: f64, shake: (f64, f64)) -> View {
        let o = &self.opts;
        let c = self.floor.to_world(center.0, center.1, 0.0);
        let target = [c[0], c[1] + o.aim_h, c[2]];
        let dist = o.dist1 / zoom;
        let mut cam = if (o.pitch - 90.0).abs() < 1e-9 {
            straight_down(target, dist, yaw, o.fov, o.sy)
        } else {
            Cam::new(target, dist, yaw, o.pitch, o.fov, Some(o.sy), 0.0, NEAR)
        };
        cam.cx += shake.0;
        cam.cy += shake.1;
        View {
            cam,
            ortho: None,
            floor: self.floor,
            center,
            zoom,
        }
    }

    /// The zoom at which every floor point of `pts` lies inside the screen box `fit` (x0, y0, x1, y1) when looking
    /// at `center` (60 bisection steps between zoom 1/100 and 100, on the zoom's logarithm). For a game whose
    /// "whole field" view is zoom 1 of its own. If the points do not fit even at the smallest zoom, that zoom.
    pub fn zoom_to_fit(&self, center: (f64, f64), pts: &[(f64, f64, f64)], fit: (i32, i32, i32, i32)) -> f64 {
        let (bx0, by0, bx1, by1) = (f64::from(fit.0), f64::from(fit.1), f64::from(fit.2), f64::from(fit.3));
        let inside = |zoom: f64| {
            let v = self.view(center, zoom, 0.0, (0.0, 0.0));
            pts.iter().all(|&(x, y, h)| {
                let (sx, sy) = v.to_screen(x, y, h);
                v.depth(x, y, h) > v.near() && bx0 <= sx && sx <= bx1 && by0 <= sy && sy <= by1
            })
        };
        let (mut lo, mut hi) = (bf_core::dmath::ln(0.01), bf_core::dmath::ln(100.0));
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if inside(bf_core::dmath::exp(mid)) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        bf_core::dmath::exp(lo)
    }
}

impl Kit {
    /// The camera looking at floor point `center` with `zoom`, yaw and shake: [`Eye::view`] of the kit's [`Kit::eye`].
    pub fn view(&self, center: (f64, f64), zoom: f64, yaw: f64, shake: (f64, f64)) -> View {
        self.eye.view(center, zoom, yaw, shake)
    }

    /// A straight-down orthographic view (a page, a table, a map seen from above): floor point (x, y) at any
    /// height draws at `((x - cx) z + 180, (y - cy) z + sy)`, `z` = `px_per_unit` screen pixels per floor unit,
    /// `sy` = [`KitOptions::sy`](super::KitOptions::sy), plus the shake. Depth is the camera's height minus the
    /// point's, the camera standing where Boxing's perspective camera (its field of view) would show the floor at
    /// this scale: `f * scale / z` world units up. Every pixel's ray goes straight down, so
    /// [`View::to_plane`] always hits. Its [`View::zoom`] is `px_per_unit`.
    pub fn ortho_view(&self, center: (f64, f64), px_per_unit: f64, shake: (f64, f64)) -> View {
        let o = self.options();
        let s = self.floor().scale();
        let c = self.floor().to_world(center.0, center.1, 0.0);
        let f_boxing = H as f64 / 2.0 / dmath::tan(radians(o.fov) / 2.0);
        let top = f_boxing * s / px_per_unit;
        let cam = Cam {
            pos: [c[0], top, c[2]],
            m: [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, -1.0, 0.0]],
            f: px_per_unit / s,
            cx: W as f64 / 2.0 + shake.0,
            cy: o.sy + shake.1,
            near: NEAR,
            target: c,
        };
        View {
            cam,
            ortho: Some(Ortho {
                z: px_per_unit,
                sy: o.sy,
                shake,
            }),
            floor: *self.floor(),
            center,
            zoom: px_per_unit,
        }
    }

    /// The zoom at which every floor point of `pts` lies inside the screen box `fit`: [`Eye::zoom_to_fit`] of the
    /// kit's [`Kit::eye`].
    pub fn zoom_to_fit(&self, center: (f64, f64), pts: &[(f64, f64, f64)], fit: (i32, i32, i32, i32)) -> f64 {
        self.eye.zoom_to_fit(center, pts, fit)
    }
}

/// Boxing's camera looking straight down (pitch 90), with the basis built here: `Cam::new`'s right vector is the
/// cross product of the forward and the world's up, which vanishes looking straight down. Screen right is the
/// floor's +x and screen down its +y (yaw 0; a yaw turns them as `Cam::new` turns a camera near pitch 90), the
/// camera `dist` over the target, the focal length and optical centre as `Cam::new`'s.
fn straight_down(target: V3, dist: f64, yaw: f64, fov: f64, sy: f64) -> Cam {
    let yr = radians(yaw);
    let right = [dmath::cos(yr), 0.0, -dmath::sin(yr)];
    let fwd = [0.0, -1.0, 0.0];
    let up = v3::cross(right, fwd);
    let half = H as f64 / 2.0;
    Cam {
        pos: [target[0], target[1] + dist, target[2]],
        m: [right, up, fwd],
        f: half / dmath::tan(radians(fov) / 2.0),
        cx: W as f64 / 2.0,
        cy: sy,
        near: NEAR,
        target,
    }
}
