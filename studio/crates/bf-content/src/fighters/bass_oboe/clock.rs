//! The bass oboe itself, drawn in pixels: whole (shut), or taken apart at the joint into a clock's two hands, the body
//! with its bulb bell and the silver question mark of its crook. Simple shapes until its own builder's are merged.

use bf_core::dmath;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::img::Img;

use super::kit::{P2, px};

/// A hand of the clock.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hand {
    /// Its hinge: across the screen, down it toward the camera, and up.
    pub hinge: V3,
    /// Where it points: 0 right, more of it turning toward the camera.
    pub bearing: f64,
    /// How much higher its tip is than its hinge.
    pub lift: f64,
    /// Since it jumped, 0 to 1.
    pub glint: Option<f64>,
    /// The bearing it came from, while it jumps.
    pub smear: Option<f64>,
}

const BODY: V3 = [58.0, 82.0, 176.0];
const SILVER: V3 = [208.0, 221.0, 247.0];
const EDGE: V3 = [198.0, 214.0, 248.0];
const INK: V3 = [12.0, 11.0, 30.0];

fn point(cam: &Cam, h: &Hand, s: f64) -> P2 {
    let (c, n) = (dmath::cos(h.bearing), dmath::sin(h.bearing));
    px(
        cam,
        h.hinge[0] + s * c,
        h.hinge[1] + s * n,
        h.hinge[2] + h.lift * s / 3.2,
    )
    .0
}

fn disc(fr: &mut Img<f32>, c: P2, r: f64, col: V3) {
    let n = r.ceil() as i64;
    for dy in -n..=n {
        for dx in -n..=n {
            let (x, y) = (c.0.round() as i64 + dx, c.1.round() as i64 + dy);
            let inside = (dx * dx + dy * dy) as f64 <= (r + 0.3) * (r + 0.3);
            if inside && x >= 0 && y >= 0 && x < W as i64 && y < H as i64 {
                let at = fr.at(x as usize, y as usize);
                fr.data[at..at + 3].copy_from_slice(&col.map(|v| v as f32));
            }
        }
    }
}

/// Discs along the hand from `a` to `b` out, `r` pixels: ink, a pale edge, then its colour.
fn rod(fr: &mut Img<f32>, cam: &Cam, h: &Hand, parts: &[(f64, f64, f64, V3)]) {
    for (grow, pale) in [(2.0, Some(INK)), (1.0, Some(EDGE)), (0.0, None)] {
        for &(a, b, r, col) in parts {
            let n = ((b - a) * 40.0).ceil().max(1.0) as usize;
            for i in 0..=n {
                let s = a + (b - a) * i as f64 / n as f64;
                disc(fr, point(cam, h, s), r + grow, pale.unwrap_or(col));
            }
        }
    }
}

fn smear(fr: &mut Img<f32>, cam: &Cam, h: &Hand, len: f64) {
    let Some(from) = h.smear else {
        return;
    };
    for u in [0.45, 0.75] {
        let g = Hand {
            bearing: from + (h.bearing - from) * u,
            ..*h
        };
        for i in 0..20 {
            let s = len * (0.55 + 0.45 * f64::from(i) / 20.0);
            disc(fr, point(cam, &g, s), 1.5 * u, EDGE);
        }
    }
}

/// The minute hand: the body and its bulb bell.
pub(super) fn minute(fr: &mut Img<f32>, cam: &Cam, h: &Hand) {
    smear(fr, cam, h, 3.2);
    rod(
        fr,
        cam,
        h,
        &[(0.8, 2.64, 3.0, BODY), (2.75, 3.0, 6.5, BODY), (3.1, 3.15, 4.5, SILVER)],
    );
}

/// The hour hand: the crook.
pub(super) fn hour(fr: &mut Img<f32>, cam: &Cam, h: &Hand) {
    smear(fr, cam, h, 2.3);
    rod(fr, cam, h, &[(0.8, 1.5, 2.5, SILVER), (1.6, 2.2, 5.0, SILVER)]);
}

/// The whole instrument, the crook `seat`ed (0 at the hinge, 1 in the body).
pub(super) fn shut(fr: &mut Img<f32>, cam: &Cam, hinge: V3, bearing: f64, lift: f64, seat: f64) {
    let h = Hand {
        hinge,
        bearing,
        lift,
        glint: None,
        smear: None,
    };
    let _ = seat;
    hour(fr, cam, &h);
    minute(fr, cam, &h);
}
