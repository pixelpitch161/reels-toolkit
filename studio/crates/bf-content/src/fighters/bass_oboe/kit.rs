//! What the parts of the BASS OBOE's look share: the screen's floor axes, points on the screen, colour ramps.

use bf_picture::camera::{Cam, V3};
use bf_picture::config::BAYER;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::to_world;

/// A point on the screen, in the small picture's pixels.
pub(super) type P2 = (f64, f64);

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// A point (or a way) of the ring in the screen's floor axes: X across to the right, Z down toward the camera.
pub(super) fn xz(p: [f64; 2]) -> [f64; 2] {
    [(p[0] - p[1]) * S2, (p[0] + p[1]) * S2]
}

/// The ring's point (or way) at `x` across and `z` down the screen.
pub(super) fn ring(x: f64, z: f64) -> [f64; 2] {
    [(x + z) * S2, (z - x) * S2]
}

/// The point `x` across, `z` down the screen and `y` high, on the screen, and how deep it is.
pub(super) fn px(cam: &Cam, x: f64, z: f64, y: f64) -> (P2, f64) {
    let r = ring(x, z);
    let w = [to_world(r[0], r[1], y)];
    (cam.wp(&w)[0], cam.depth(&w)[0])
}

/// `ramp` at `v` (0 its first colour, 1 its last), in flat steps, dithered by the pixel's own threshold `soft` of a
/// step (0 none).
pub(super) fn ramp(ramp: &[V3], v: f64, x: usize, y: usize, soft: f64) -> V3 {
    let n = ramp.len();
    let b = (BAYER[y % 4][x % 4] - 0.5) * soft;
    let i = (v.clamp(0.0, 1.0) * n as f64 + b).floor().clamp(0.0, (n - 1) as f64);
    ramp[i as usize]
}

pub(super) fn mix(a: V3, b: V3, s: f64) -> V3 {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * s)
}

/// 0 below `a`, 1 above `b`, smooth between.
pub(super) fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// How long what the clock and the years left on the picture takes to go when a special starts.
const GOES: f64 = 0.06;
/// How long the dial takes to come back after it.
const BACK: f64 = 0.4;

/// When its specials have the ring: from when (a windup included) to when. What the clock and the years left on the
/// picture, words and marks in the canvas, makes room for them.
#[derive(Clone, Debug, Default)]
pub(super) struct Specials(Vec<[f64; 2]>);

impl Specials {
    pub fn read(p: &PictureCtx, k: usize) -> Specials {
        let mut all: Vec<[f64; 2]> = Vec::new();
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            match e.kind.as_str() {
                "bow_wind" | "bow_start" | "bor_start" | "bog_start" => {
                    // (a windup and the blow after it are one)
                    if all.last().is_none_or(|s| s[1] <= e.t) {
                        all.push([e.t, f64::INFINITY]);
                    }
                }
                "bow_end" | "bor_end" | "bog_end" => {
                    if let Some(s) = all.last_mut() {
                        s[1] = s[1].min(e.t);
                    }
                }
                _ => {}
            }
        }
        Specials(all)
    }

    /// How much is left at `t` of something that came at `t0`: a special that starts on that very step or later takes it
    /// away.
    pub fn leave(&self, t0: f64, t: f64) -> f64 {
        let next = self.0.iter().map(|s| s[0]).find(|&s| s >= t0 - 1e-6);
        next.map_or(1.0, |s| 1.0 - ss(0.0, GOES, t - s))
    }

    /// How much of the dial is there at `t`: none of it while a special has the ring.
    pub fn clear(&self, t: f64) -> f64 {
        let now = self.0.iter().rev().find(|s| s[0] <= t);
        now.map_or(1.0, |s| {
            if t < s[1] {
                1.0 - ss(0.0, GOES, t - s[0])
            } else {
                ss(0.0, BACK, t - s[1])
            }
        })
    }
}
