//! What the arenas have in common whose camera stands still: they are painted once for a fight, as the camera at rest sees
//! them, and moved with the picture when the camera shakes or the hall tips over.

use super::PictureCtx;
use super::entrance::people::{Seat, Stir};
use super::entrance::px::{self, Layer};
use super::state::BallState;
use crate::camera::{Cam, V3};
use crate::config::{H, W};
use crate::img::{Img, Rgb8};
use crate::raster::Frame;
use crate::scene::{self, AP};
use crate::v3;

/// How far the camera `cam` has shaken from its place `home`, in whole pixels.
pub(super) fn shake(home: &Cam, cam: &Cam) -> (i32, i32) {
    ((cam.cx - home.cx).round() as i32, (cam.cy - home.cy).round() as i32)
}

/// The still picture as the camera has it at this moment: shaken by whole pixels, or tipped over with the hall.
pub(super) fn seen(home: &Cam, p: &PictureCtx, cam: &Cam, t: f64, still: &Rgb8) -> Rgb8 {
    if !p.tipped(t) {
        return px::shifted(still, shake(home, cam));
    }
    // the picture hangs upright in the hall, through the middle of the ring
    let (n, o) = (home.view(), home.target);
    let mut out = Img::new(W, H, 3);
    let xs: Vec<f64> = (0..W).map(|x| x as f64).collect();
    for y in 0..H {
        let rays = cam.pixel_rays(&xs, &vec![y as f64; W]);
        for (x, d) in rays.iter().enumerate() {
            let along = v3::dot(*d, n);
            let k = v3::dot(v3::sub(o, cam.pos), n) / if along == 0.0 { 1e-9 } else { along };
            let s = home.wp(&[v3::add(cam.pos, v3::scale(*d, k))])[0];
            let sx = s.0.round().clamp(0.0, (W - 1) as f64) as usize;
            let sy = s.1.round().clamp(0.0, (H - 1) as f64) as usize;
            out.px_mut(x, y).copy_from_slice(still.px(sx, sy));
        }
    }
    out
}

/// Draws the painted corner post `corner`, moved in the hall by `shift`.
pub(super) fn post(home: &Cam, l: &Layer, fr: &mut Frame, cam: &Cam, corner: usize, shift: V3) {
    let [sx, sz] = scene::CORNERS[corner];
    let foot = scene::to_world(sx, sz, 0.0);
    let at = |c: &Cam, by: V3| c.wp(&[v3::add(foot, by)])[0];
    let (to, from) = (at(cam, shift), at(home, [0.0; 3]));
    let (x0, y0) = (
        l.x + (to.0 - from.0).round() as i32,
        l.y + (to.1 - from.1).round() as i32,
    );
    let far = cam.depth(&[foot])[0] as f32;
    for y in 0..l.art.h {
        for x in 0..l.art.w {
            let p = l.art.px(x, y);
            let (i, j) = (x0 + x as i32, y0 + y as i32);
            if p[3] > 0 && (0..W as i32).contains(&i) && (0..H as i32).contains(&j) {
                fr.pil.px_mut(i as usize, j as usize).copy_from_slice(&p[..3]);
                fr.dep.data[j as usize * W + i as usize] = far;
            }
        }
    }
}

/// The painted canvas under `(sx, sz)`; `None` where the camera at rest does not see it.
pub(super) fn canvas(home: &Cam, seen: &[[f32; 3]], sx: f64, sz: f64) -> Option<V3> {
    let s = home.wp(&[scene::to_world(sx, sz, 0.0)])[0];
    let (x, y) = ((s.0 + 1e-6).round(), (s.1 + 1e-6).round());
    if !(0.0..W as f64).contains(&x) || !(0.0..H as f64).contains(&y) {
        return None;
    }
    let c = seen[y as usize * W + x as usize];
    (c[0] >= 0.0).then(|| c.map(f64::from))
}

/// The canvas under every pixel of the camera at rest; below 0 where there is none.
pub(super) fn canvas_seen(home: &Cam, of: impl Fn(f64, f64) -> V3) -> Vec<[f32; 3]> {
    let xs: Vec<f64> = (0..W).map(|x| x as f64).collect();
    let mut out = Vec::with_capacity(W * H);
    for y in 0..H {
        let (gx, gz, _) = home.ground_hit(&xs, &vec![y as f64; W], 0.0);
        for x in 0..W {
            let (sx, sz) = scene::to_ring(gx[x], gz[x]);
            let on = sx.abs() <= AP && sz.abs() <= AP;
            out.push(if on { of(sx, sz).map(|v| v as f32) } else { [-1.0; 3] });
        }
    }
    out
}

/// What the looks and the bold hit effects do to one in the crowd at `t`.
pub(super) fn stir<'a>(p: &'a PictureCtx, t: f64, fs: &'a [BallState; 2]) -> impl Fn(&Seat) -> Stir + 'a {
    let afx = &p.arena_fx;
    let balls: [Option<[f64; 2]>; 2] = std::array::from_fn(|k| (afx.on && fs[k].vis).then_some(fs[k].p));
    move |s: &Seat| {
        let (up, lamp) = p.crowd_wave(t, (f64::from(s.x), f64::from(s.y)));
        Stir {
            up,
            lamp,
            duck: if afx.on { afx.duck(s.row, s.at, &balls, t) } else { 0.0 },
        }
    }
}

/// How hard each fighter has just been hit: 1 as the blow lands, gone a quarter of a second later.
pub(super) fn hits(p: &PictureCtx, t: f64) -> [f64; 2] {
    let mut hit = [0.0f64; 2];
    for i in p.events_between(t - 0.25, t, &["hit"]) {
        let e = p.event(i);
        if let Ok(on @ 0..2) = usize::try_from(e.i(3)) {
            hit[on] = hit[on].max(1.0 - (t - e.t) / 0.25);
        }
    }
    hit
}

/// How much the crowd laughs at `t`.
pub(super) fn laugh(p: &PictureCtx, t: f64) -> f64 {
    (p.looks.iter().enumerate())
        .filter(|(k, _)| !p.fx_muted[*k])
        .filter_map(|(_, l)| l.crowd_laugh(p, t))
        .fold(0.0, f64::max)
}
