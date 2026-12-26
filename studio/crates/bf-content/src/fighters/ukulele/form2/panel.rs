//! Its half of the VS card: one looks into a wave that is about to close, and in its eye, before the evening sun, somebody very
//! small is having a very good time.

use bf_core::dmath::{self, TAU};
use bf_picture::camera::V3;
use bf_picture::img::RgbF;
use bf_picture::title::layout;

use super::ink::{INK, KOA, KOA_D, P2, PINK, ROSE};
use super::tube::{Eye, evening, lip};
use super::water::{FOAM, FOAM_D};

/// How many pictures the panel loops through.
pub(in crate::fighters::ukulele) const FRAMES: usize = 18;

/// The wave's eye on the top left panel and on the bottom right one, where the names leave room for it; half its size.
const EYES: [P2; 2] = [(196.0, 47.0), (214.0, 566.0)];
const SIZE: P2 = (92.0, 37.0);

/// Somebody very small on a board, its middle at `c`: the colour at `(x, y)`.
fn surfer(x: f64, y: f64, c: P2, tilt: f64) -> Option<V3> {
    let (dx, dy) = (x - c.0, y - c.1);
    let ball = dmath::hypot(dx, dy);
    if ball < 6.6 {
        // the instrument in it: a line and a dot
        let wood = (dx.abs() < 1.1 && dy < 1.0 && dy > -4.5) || dmath::hypot(dx, dy - 2.6) < 2.6;
        return Some(if wood { KOA_D } else { ROSE });
    }
    if ball < 8.0 {
        return Some(PINK);
    }
    let (u, v) = (dx, dy - 13.0 - tilt * dx);
    if (dx.abs() - 3.0).abs() < 1.2 && (7.0..12.5).contains(&dy) {
        return Some(PINK);
    }
    let board = (u / 17.0) * (u / 17.0) + (v / 2.6) * (v / 2.6);
    if board < 1.0 {
        return Some(if u > 11.0 { PINK } else { KOA });
    }
    if ball < 9.4 || ((u / 18.6) * (u / 18.6) + (v / 4.0) * (v / 4.0)) < 1.0 {
        return Some(INK);
    }
    None
}

/// Picture `i` of [`FRAMES`] of the panel.
pub(in crate::fighters::ukulele) fn draw(base: &mut RgbF, i: usize) {
    let u = i as f64 / FRAMES as f64;
    let turn = TAU * u;
    for y in 0..base.h {
        for x in 0..base.w {
            // (each panel keeps to its side of the divider)
            let c = EYES[usize::from(layout::side().px(x, y)[0] <= 0.0)];
            let eye = Eye {
                c,
                r: SIZE,
                flow: u,
                wound: 0.0,
                breath: 0.02 * dmath::sin(turn),
                phase: [turn, turn, turn],
            };
            let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
            let col = match eye.at(fx, fy) {
                Err(wall) => wall,
                Ok(rim) => {
                    let sun = (c.0 + 34.0, c.1 + 3.0);
                    let at = (c.0 - 34.0 + 7.0 * dmath::sin(turn), c.1 + 3.0 + 2.5 * dmath::cos(turn));
                    // its track: from the wall behind it to its board
                    let far = at.0 - 15.0 - fx;
                    let wide = 2.2 + 0.04 * far;
                    let track = far > 0.0 && (fy - at.1 - 14.0 + 0.0022 * far * far).abs() < wide;
                    let seen = surfer(fx, fy, at, 0.12 * dmath::sin(turn)).unwrap_or_else(|| {
                        if track {
                            if (far / 7.0 + 2.0 * u).rem_euclid(1.0) < 0.3 {
                                FOAM_D
                            } else {
                                FOAM
                            }
                        } else {
                            evening(fx, fy, sun, u)
                        }
                    });
                    lip(rim, seen)
                }
            };
            base.px_mut(x, y).copy_from_slice(&col);
        }
    }
}
