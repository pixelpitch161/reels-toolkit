//! The floor in the world and one frame's camera: [`FloorSpec`], [`Floor`], [`View`], [`Kit::view`] and
//! [`Kit::zoom_to_fit`].

use super::Kit;
use crate::camera::{Cam, NEAR, V3};
use crate::scene::R_BALL;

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
    /// The floor of a checked spec (see [`Kit::new`]).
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

/// One frame's camera: Boxing's [`Cam`] looking at a floor point.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    cam: Cam,
    floor: Floor,
    center: (f64, f64),
    zoom: f64,
}

impl View {
    /// The screen point of floor point (x, y, h), unrounded (`Cam::wp`).
    pub fn to_screen(&self, x: f64, y: f64, h: f64) -> (f64, f64) {
        self.cam.wp(&[self.floor.to_world(x, y, h)])[0]
    }

    /// Many at once (one `Cam::wp` call).
    pub fn to_screen_all(&self, pts: &[(f64, f64, f64)]) -> Vec<(f64, f64)> {
        let w: Vec<V3> = pts.iter().map(|&(x, y, h)| self.floor.to_world(x, y, h)).collect();
        self.cam.wp(&w)
    }

    /// The camera depth of a floor point (`Cam::depth`): larger is further.
    pub fn depth(&self, x: f64, y: f64, h: f64) -> f64 {
        self.cam.depth(&[self.floor.to_world(x, y, h)])[0]
    }

    /// Screen pixels per floor unit at a point.
    pub fn px_per_unit(&self, x: f64, y: f64, h: f64) -> f64 {
        self.cam.f / self.depth(x, y, h) * self.floor.scale
    }

    /// The floor point under a screen pixel on the plane of height `h` (`Cam::ground_hit`'s ray), or `None` where
    /// the pixel's ray does not reach the plane in front of the camera (above the horizon, or a plane above the
    /// camera).
    pub fn to_plane(&self, sx: f64, sy: f64, h: f64) -> Option<(f64, f64)> {
        let (w, _) = plane_hit(&self.cam, self.cam.pixel_rays(&[sx], &[sy])[0], h * self.floor.scale)?;
        let (x, y, _) = self.floor.from_world(w);
        Some((x, y))
    }

    /// The floor point the camera looks at.
    pub fn center(&self) -> (f64, f64) {
        self.center
    }

    /// Its zoom (1 is Boxing's framing).
    pub fn zoom(&self) -> f64 {
        self.zoom
    }

    /// The camera itself, for Boxing's own world-point helpers (`bold::*`, `fx::*`, `raster::Frame`).
    pub fn cam(&self) -> &Cam {
        &self.cam
    }

    /// The floor's mapping.
    pub fn floor(&self) -> &Floor {
        &self.floor
    }
}

/// Where a pixel ray `dw` (from [`Cam::pixel_rays`]: its camera-z component is 1) meets the world plane `y = y0`:
/// the world point and the camera depth, or `None` when the ray does not reach it in front of the camera. As
/// `Cam::ground_hit`, but a ray that does not point toward the plane misses instead of hitting far away.
pub(super) fn plane_hit(cam: &Cam, dw: V3, y0: f64) -> Option<(V3, f64)> {
    let t = (y0 - cam.pos[1]) / dw[1];
    (t.is_finite() && t > cam.near).then(|| ([cam.pos[0] + t * dw[0], y0, cam.pos[2] + t * dw[2]], t))
}

impl Kit {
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
        let mut cam = Cam::new(target, o.dist1 / zoom, yaw, o.pitch, o.fov, Some(o.sy), 0.0, NEAR);
        cam.cx += shake.0;
        cam.cy += shake.1;
        View {
            cam,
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
                v.depth(x, y, h) > v.cam.near && bx0 <= sx && sx <= bx1 && by0 <= sy && sy <= by1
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
