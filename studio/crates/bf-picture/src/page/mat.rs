//! The mats the balls stand on (the better version, r02 3.3): a square cream card a ball, laid on the page a little
//! crooked. Round its edge runs a band in the side's colour that is the measure of the ball's HP: full it goes all the
//! way round, clockwise from the middle of the top edge, and it runs down with the drink; what is lost stays dark, what
//! a blow just took is cream for a moment. So a quarter of the band is one edge of the square, and anybody reads it off.
//!
//! A mat covers what is printed under it. It lies in the balls' shadows and in the strikes' light as the paper does, but
//! the lamp's pool does not touch it: a band reads as well outside the pool as in it. It stays where it is, whatever
//! its ball does, also when the ball is gone: then it is grey, and the rest sign on it says who is silent now; a moment
//! later it sinks into the dark, for a cream card would draw the eye from those who still play. Only a blow that knocks its
//! ball to another place takes it along ([`turned`]).

use bf_core::dmath;

use super::Draw;
use super::balls::drawn_r;
use super::glass::{FADED, LOST, NOMINAL};
use super::lit::{World, glass_lamp};
use super::strike::geom::{TAU, len};
use super::strike::{INK, WHITE, mix};
use crate::camera::V3;
use crate::config::{H, W, ss};
use crate::img::Rgb8;

/// Half a mat's side in balls (1 is the radius a ball is drawn with), and how far its corners reach.
pub(crate) const HALF: f64 = 1.346;
/// How round its corners are and how wide its band is, shares of half its side; how much of the band is its bright
/// outer edge.
const ROUND: f64 = 0.24;
const BAND: f64 = 0.142;
const EDGE: f64 = 0.38;
/// The card, and the band where the ball lost it: that much of the side's colour.
const CARD: V3 = [244.0, 234.0, 212.0];
const SPENT: f64 = 0.40;
/// The most a mat is turned, radians.
const CROOKED: f64 = 0.17;
/// The mat's shadow on the paper: how far it falls (pixels at [`NOMINAL`]), how soft it is and how dark.
const SHADOW: ((f64, f64), f64, f64) = ((2.0, 3.0), 2.4, 0.42);
/// The ball's shadow on its mat: how far it lies from under the ball, how much farther a ball lifted by its radius has
/// it, how soft it is and how dark.
const UNDER: (f64, f64, f64, f64) = (0.13, 0.85, 0.09, 0.46);
/// How wide a notch in the band is, a share of the mat's half side.
const NOTCH: f64 = 0.075;
/// How many dashes the band of side B has where the two sides look alike.
const DASHES: f64 = 24.0;

/// The rest sign on the mat of a ball that is gone: its line, pixels at [`NOMINAL`] from the mat's middle, and half as
/// wide as it is drawn.
const REST: [(f64, f64); 6] = [
    (-6.0, -24.0),
    (5.0, -12.0),
    (-3.0, -3.0),
    (6.0, 6.0),
    (-5.0, 14.0),
    (3.0, 23.0),
];
const STROKE: f64 = 3.4;
/// The card of a ball that is gone and the sign on it, once they have sunk into the dark.
const SUNK: [V3; 2] = [[70.0, 60.0, 66.0], [146.0, 132.0, 122.0]];

/// What a mat's band shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Band {
    /// How much of its HP the ball has, 0 to 1, and how much it had: the piece between is just lost, and cream.
    pub level: f64,
    pub old: f64,
    /// How white the band is: it calls the ball that shoots, and the one that is nearly out.
    pub lit: f64,
    /// How much colour it has lost, 0 to 1.
    pub faded: f64,
    /// How far it has turned to the winners' gold, 0 to 1.
    pub gold: f64,
    /// The piece the shot in the air will take for sure, and what it may take besides, shares of the band.
    pub taken: f64,
    pub maybe: f64,
    /// Where each of the ball's glasses but the last is empty, shares of the band: a notch cuts it there.
    pub ends: &'static [f64],
}

/// A mat on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Mat {
    /// Its middle, a page point, and how far it is turned, radians.
    pub at: (f64, f64),
    pub turn: f64,
    /// Its side's colour, and whether its band is dashed with it (where the two sides look alike).
    pub col: V3,
    pub dashed: bool,
    pub band: Band,
    /// How big the rest sign on it is, 0 (none) to 1, and how far it has sunk into the dark, 0 to 1.
    pub rest: f64,
    pub sunk: f64,
}

/// How far the mat of the ball `ball` is turned, its own way in the match of the seed `seed`.
pub(crate) fn crooked(seed: u64, ball: usize) -> f64 {
    (super::strike::geom::rnd(seed ^ 0x6D61_7473, ball as u64) - 0.5) * 2.0 * CROOKED
}

/// How far the mat of the ball `ball` is turned in the frame `d`, which the video has at its time `now`: one that is knocked
/// over the page turns round once on its way.
pub(crate) fn turned(d: &Draw, ball: usize, now: f64) -> f64 {
    let spun = (d.pic.scene.lives.slid(ball, now)).map_or(0.0, |s| s.side() * TAU * s.gone(now));
    crooked(d.m().seed, ball) + spun
}

/// The winners' gold on a band.
pub(crate) const GOLD: V3 = [246.0, 184.0, 44.0];

/// Where a point lies on a mat: `off` pixels out of its edge (below 0 inside) and which share of the way round it, 0 to
/// 1, clockwise from the middle of its top edge.
struct Spot {
    off: f64,
    round: f64,
}

/// The point (`x`, `y`) of the screen seen from the mat of half side `s` pixels at `c`, `cos` and `sin` of its turn.
fn spot((x, y): (f64, f64), c: (f64, f64), s: f64, (cos, sin): (f64, f64)) -> Spot {
    let (dx, dy) = (x - c.0, y - c.1);
    let (a, b) = (dx * cos + dy * sin, dy * cos - dx * sin);
    let corner = ROUND * s;
    let (qx, qy) = (a.abs() - (s - corner), b.abs() - (s - corner));
    let off = len(qx.max(0.0), qy.max(0.0)) + qx.max(qy).min(0.0) - corner;
    let round = match (a.abs() > b.abs(), a > 0.0, b > 0.0) {
        (true, true, _) => 0.25 + b / s / 8.0,
        (true, false, _) => 0.75 - b / s / 8.0,
        (false, _, true) => 0.5 - a / s / 8.0,
        (false, _, false) => a / s / 8.0,
    };
    Spot {
        off,
        round: round.rem_euclid(1.0),
    }
}

/// Lays the mats `mats` on the paper's colours before light `paper` (a screen pixel each) in the frame `d`, their
/// shadows first, and marks the pixels they cover in `covers`.
pub(crate) fn lay(paper: &mut Rgb8, covers: &mut [bool], d: &Draw, mats: &[Mat]) {
    let r = drawn_r(d.z());
    let (s, px) = (HALF * r, (r / NOMINAL).max(0.8));
    let reach = 1.42 * s + 4.0 * px;
    let around = |mat: &Mat| {
        let c = d.at(mat.at.0, mat.at.1);
        let (xa, ya) = ((c.0 - reach).floor().max(0.0), (c.1 - reach).floor().max(0.0));
        let (xb, yb) = ((c.0 + reach).ceil().min(W as f64), (c.1 + reach).ceil().min(H as f64));
        let turned = (dmath::cos(mat.turn), dmath::sin(mat.turn));
        (xb > xa && yb > ya).then_some((c, turned, xa as usize..xb as usize, ya as usize..yb as usize))
    };
    let ((ox, oy), soft, dark) = SHADOW;
    for mat in mats {
        let Some((c, turned, xs, ys)) = around(mat) else {
            continue;
        };
        for y in ys {
            for x in xs.clone() {
                let at = (x as f64 + 0.5 - ox * px, y as f64 + 0.5 - oy * px);
                let k = dark * ss(soft * px, -soft * px, spot(at, c, s, turned).off);
                if k > 0.0 {
                    for o in paper.px_mut(x, y) {
                        *o = (f64::from(*o) * (1.0 - k)).round() as u8;
                    }
                }
            }
        }
    }
    for mat in mats {
        let Some((c, turned, xs, ys)) = around(mat) else {
            continue;
        };
        let b = &mat.band;
        let col = mix(mix(mat.col, FADED, 0.7 * b.faded), GOLD, b.gold);
        let full = mix(col, WHITE, b.lit);
        let wide = (BAND * s).max(2.6);
        let line = mix(col, INK, 0.55);
        let (card, sign) = (mix(CARD, SUNK[0], mat.sunk), mix(INK, SUNK[1], mat.sunk));
        let rest = REST.map(|(x, y)| (c.0 + x * mat.rest * r / NOMINAL, c.1 + y * mat.rest * r / NOMINAL));
        // (the way round is eight half sides long)
        let notched = |u: f64| b.ends.iter().any(|end| (u - end).abs() * 8.0 < 0.5 * NOTCH);
        let written = |x: f64, y: f64| mat.rest > 0.0 && near(&rest, (x, y)) < STROKE * mat.rest * r / NOMINAL;
        for y in ys {
            for x in xs.clone() {
                let at = spot((x as f64 + 0.5, y as f64 + 0.5), c, s, turned);
                if at.off > px.max(1.0) {
                    continue;
                }
                covers[y * W + x] = true;
                let c = if at.off > 0.0 || at.off > -wide && notched(at.round) {
                    INK
                } else if at.off > -wide {
                    let u = at.round;
                    let bright = at.off > -wide * EDGE;
                    let dash = mat.dashed && (u * DASHES).fract() < 0.5;
                    let own = match (dash, bright) {
                        (true, _) => WHITE,
                        (_, true) => mix(full, WHITE, 0.42),
                        _ => full,
                    };
                    if u < b.level - b.taken - b.maybe {
                        own
                    } else if u < b.level - b.taken {
                        LOST
                    } else if u < b.level {
                        mix(col, WHITE, 0.55)
                    } else if u < b.old {
                        LOST
                    } else {
                        col.map(|c| c * SPENT)
                    }
                } else if at.off > -wide - px.max(1.0) {
                    line
                } else if written(x as f64 + 0.5, y as f64 + 0.5) {
                    sign
                } else {
                    card
                };
                for (o, c) in paper.px_mut(x, y).iter_mut().zip(c) {
                    *o = c.round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
}

/// How far the point `p` is from the line through `pts`.
fn near(pts: &[(f64, f64)], p: (f64, f64)) -> f64 {
    (pts.windows(2))
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let u = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
            len(p.0 - a.0 - u * dx, p.1 - a.1 - u * dy)
        })
        .fold(f64::INFINITY, f64::min)
}

/// The mat at the page point (`x`, `y`) of the world `w`, its colour before light `alb`: in its ball's shadow and in the
/// strikes' light, and as dim as a lights-out has the balls, but never out of the lamp's pool.
pub(crate) fn lit(w: &World, x: f64, y: f64, alb: V3) -> V3 {
    let z = w.d.z();
    let mut dark = 0.0_f64;
    for b in &w.balls {
        let r = b.r / z;
        let (dx, dy) = (x - b.at.0, y - b.at.1);
        if dx.abs() > 3.0 * r || dy.abs() > 3.0 * r {
            continue;
        }
        let (kx, ky) = (b.at.0 - w.key[0], b.at.1 - w.key[1]);
        let long = len(kx, ky).max(1e-6);
        // (straight down the page where the lamp hangs right over it)
        let off = r * (UNDER.0 + UNDER.1 * b.lift);
        let (sx, sy) = (dx - (0.6 * kx / long + 0.2) * off, dy - (0.4 * ky / long + 0.75) * off);
        let soft = r * UNDER.2 * (1.0 + 3.0 * b.lift);
        let k = ss(r + soft, r - soft, len(sx, sy)) * UNDER.3 / (1.0 + 0.6 * b.lift);
        dark = dark.max(k);
    }
    let room = glass_lamp(w.dim);
    let light = w.struck.lit([x, y, 0.0], [0.0, 0.0, 1.0], [room * (1.0 - dark); 3]);
    [alb[0] * light[0], alb[1] * light[1], alb[2] * light[2]]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The band is read clockwise from the middle of the top edge: a quarter of it ends in the middle of the right one.
    #[test]
    fn the_band_runs_clockwise_from_the_top() {
        let at = |x: f64, y: f64| spot((x, y), (0.0, 0.0), 10.0, (1.0, 0.0)).round;
        assert!(at(0.01, -9.0) < 0.01);
        assert!((at(9.0, 0.0) - 0.25).abs() < 1e-9);
        assert!((at(0.0, 9.0) - 0.5).abs() < 1e-9);
        assert!((at(-9.0, 0.0) - 0.75).abs() < 1e-9);
        assert!(at(-0.01, -9.0) > 0.99);
    }
}
