//! The mats the balls stand on (the better version, r02 3.3): a square cream card a ball, laid on the page a little
//! crooked, framed in its side's colour. On its foot hangs the ball's gauge, a glass tube lying in ink: full it reaches from
//! edge to edge in the side's colour, it runs dry from the right with the drink, what a blow just took is cream for a moment,
//! and in its last quarter it turns red. So who is nearly gone is read at a glance, as over the heads of Stage Dive's fighters
//! (the band round the card said it before, and nobody saw it: a cream band on a cream card).
//!
//! A mat covers what is printed under it. It lies in the balls' shadows and in the strikes' light as the paper does, but
//! the lamp's pool does not touch it: a gauge reads as well outside the pool as in it. It stays where it is, whatever
//! its ball does, also when the ball is gone: then it is grey, and the rest sign on it says who is silent now; a moment
//! later it sinks into the dark, loses its gauge and shrinks, for a cream card would draw the eye from those who still play.
//! Only a blow that knocks its ball to another place takes it along ([`turned`]).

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
/// How round its corners are and how wide its frame is, shares of half its side; how much of the frame is its bright
/// outer edge.
const ROUND: f64 = 0.24;
const BAND: f64 = 0.142;
const EDGE: f64 = 0.38;
/// The card.
const CARD: V3 = [244.0, 234.0, 212.0];
/// The most a mat is turned, radians.
const CROOKED: f64 = 0.17;
/// The mat's shadow on the paper: how far it falls (pixels at [`NOMINAL`]), how soft it is and how dark.
const SHADOW: ((f64, f64), f64, f64) = ((2.0, 3.0), 2.4, 0.42);
/// The ball's shadow on its mat: how far it lies from under the ball, how much farther a ball lifted by its radius has
/// it, how soft it is and how dark.
const UNDER: (f64, f64, f64, f64) = (0.13, 0.85, 0.09, 0.46);
/// How wide a notch in the gauge is, a share of the mat's half side.
const NOTCH: f64 = 0.075;
/// How many dashes the frame of side B has where the two sides look alike.
const DASHES: f64 = 24.0;
/// The gauge on the mat's foot: half its width, a share of the mat's half side; how high it is, balls, but so many pixels
/// at the least.
const GAUGE: (f64, f64, f64) = (0.96, 0.42, 8.0);
/// The ink round what it shows, a share of its height.
const FRAMED: f64 = 0.17;
/// The gauge's empty slot, and what is left of a ball that is nearly gone.
const EMPTY: V3 = [34.0, 24.0, 42.0];
const RED_HOT: V3 = [255.0, 58.0, 40.0];
/// From which share of its HP down a ball is nearly gone.
const NEARLY: f64 = 0.25;

/// How far the gauge stands out of the mat's foot of a ball drawn `r` pixels round, pixels.
pub(crate) fn foot(r: f64) -> f64 {
    (GAUGE.1 * r).max(GAUGE.2)
}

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

/// How much smaller such a card is then: who is out leaves the page to those who still play.
const SHRINKS: f64 = 0.30;

/// What a mat's gauge and its frame show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Band {
    /// How much of its HP the ball has, 0 to 1, and how much it had: the piece between is just lost, and cream.
    pub level: f64,
    pub old: f64,
    /// How white both are: they call the ball that shoots, and the one that is nearly out.
    pub lit: f64,
    /// How much colour they have lost, 0 to 1.
    pub faded: f64,
    /// How far they have turned to the winners' gold, 0 to 1.
    pub gold: f64,
    /// The piece the shot in the air will take for sure, and what it may take besides, shares of the gauge.
    pub taken: f64,
    pub maybe: f64,
    /// Where each of the ball's glasses but the last is empty, shares of the gauge: a notch cuts it there.
    pub ends: &'static [f64],
}

/// A mat on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Mat {
    /// Its middle, a page point, and how far it is turned, radians.
    pub at: (f64, f64),
    pub turn: f64,
    /// Its side's colour, and whether its frame is dashed with it (where the two sides look alike).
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

/// The winners' gold on a mat.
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
    let gauge = GAUGE.0 * s;
    let reach = 1.42 * s + foot(r) + 4.0 * px;
    let around = |mat: &Mat| {
        let c = d.at(mat.at.0, mat.at.1);
        let (xa, ya) = ((c.0 - reach).floor().max(0.0), (c.1 - reach).floor().max(0.0));
        let (xb, yb) = ((c.0 + reach).ceil().min(W as f64), (c.1 + reach).ceil().min(H as f64));
        let turned = (dmath::cos(mat.turn), dmath::sin(mat.turn));
        (xb > xa && yb > ya).then_some((c, turned, xa as usize..xb as usize, ya as usize..yb as usize))
    };
    // (one whose ball is gone shrinks as it sinks into the dark, and its gauge is drawn in under it)
    let sizes = |mat: &Mat| {
        let tall = foot(r) * (1.0 - ss(0.0, 0.8, mat.sunk));
        ([s, r, gauge].map(|v| v * (1.0 - SHRINKS * mat.sunk)), tall)
    };
    let ((ox, oy), soft, dark) = SHADOW;
    for mat in mats {
        let Some((c, turned, xs, ys)) = around(mat) else {
            continue;
        };
        let ([s, _, gauge], tall) = sizes(mat);
        for y in ys {
            for x in xs.clone() {
                let at = (x as f64 + 0.5 - ox * px, y as f64 + 0.5 - oy * px);
                let mut off = spot(at, c, s, turned).off;
                if tall > 1.0 {
                    off = off.min(plate(at, c, (s, gauge, tall), turned).0);
                }
                let k = dark * ss(soft * px, -soft * px, off);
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
        let ([s, r, gauge], tall) = sizes(mat);
        let b = &mat.band;
        let col = mix(mix(mat.col, FADED, 0.7 * b.faded), GOLD, b.gold);
        let full = mix(col, WHITE, b.lit);
        let wide = (BAND * s).max(2.6);
        let line = mix(col, INK, 0.55);
        let (card, sign) = (mix(CARD, SUNK[0], mat.sunk), mix(INK, SUNK[1], mat.sunk));
        let rest = REST.map(|(x, y)| (c.0 + x * mat.rest * r / NOMINAL, c.1 + y * mat.rest * r / NOMINAL));
        let written = |x: f64, y: f64| mat.rest > 0.0 && near(&rest, (x, y)) < STROKE * mat.rest * r / NOMINAL;
        let line_w = px.max(1.0);
        for y in ys {
            for x in xs.clone() {
                let p = (x as f64 + 0.5, y as f64 + 0.5);
                let at = spot(p, c, s, turned);
                if at.off > 0.0 {
                    // outside the card: its line, or the gauge that hangs on its foot
                    let (off, along, down) = plate(p, c, (s, gauge, tall), turned);
                    if off <= line_w && tall > 1.0 {
                        covers[y * W + x] = true;
                        let ink = (FRAMED * tall).max(1.4);
                        let c = if off > 0.6 - ink || at.off <= line_w.max(ink) {
                            INK
                        } else {
                            b.gauge(along, down / tall, (8.0 * s) / (2.0 * gauge), col)
                        };
                        for (o, c) in paper.px_mut(x, y).iter_mut().zip(c) {
                            *o = c.round().clamp(0.0, 255.0) as u8;
                        }
                        continue;
                    }
                }
                if at.off > line_w {
                    continue;
                }
                covers[y * W + x] = true;
                let c = if at.off > 0.0 {
                    INK
                } else if at.off > -wide {
                    let u = at.round;
                    let bright = at.off > -wide * EDGE;
                    let dash = mat.dashed && (u * DASHES).fract() < 0.5;
                    match (dash, bright) {
                        (true, _) => WHITE,
                        (_, true) => mix(full, WHITE, 0.42),
                        _ => full,
                    }
                } else if at.off > -wide - line_w {
                    line
                } else if written(p.0, p.1) {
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

/// Where the point (`x`, `y`) of the screen lies on the gauge of the mat of half side `s` pixels at `c`, half as wide as
/// `half` and `tall` high, `cos` and `sin` the mat's turn: how far out of the gauge's edge (below 0 inside), which share of the
/// way along it, 0 to 1 from the left, and how far down it, pixels.
fn plate(
    (x, y): (f64, f64),
    c: (f64, f64),
    (s, half, tall): (f64, f64, f64),
    (cos, sin): (f64, f64),
) -> (f64, f64, f64) {
    let (dx, dy) = (x - c.0, y - c.1);
    let (a, b) = (dx * cos + dy * sin, dy * cos - dx * sin);
    let down = b - s;
    // (it is square at the top, where the mat covers it, and a little round at the foot)
    let corner = 0.28 * tall;
    let (qx, qy) = (a.abs() - (half - corner), down - (tall - corner));
    let off = len(qx.max(0.0), qy.max(0.0)) + qx.max(qy).min(0.0) - corner;
    (off.max(-down), (a / half + 1.0) / 2.0, down)
}

impl Band {
    /// The colour of the gauge `along` (0 to 1) it and `down` (0 to 1) its height, on the mat of a ball of the colour `col`;
    /// the gauge is one `wide`th of the way round the mat long.
    fn gauge(&self, along: f64, down: f64, wide: f64, col: V3) -> V3 {
        if self
            .ends
            .iter()
            .any(|end| (along - end).abs() * 8.0 < 0.5 * NOTCH * wide)
        {
            return INK;
        }
        let hot = self.level <= NEARLY && self.gold <= 0.0;
        let own = if hot { RED_HOT } else { mix(col, WHITE, 0.24) };
        let own = mix(own, WHITE, 0.6 * self.lit);
        let c = if along < self.level - self.taken - self.maybe {
            own
        } else if along < self.level - self.taken {
            mix(own, WHITE, 0.45)
        } else if along < self.level {
            mix(own, WHITE, 0.75)
        } else if along < self.old {
            return LOST;
        } else {
            return if down < 0.36 { EMPTY.map(|c| 0.6 * c) } else { EMPTY };
        };
        // (glossy: light along its upper edge, a shade darker at its foot)
        if down < 0.36 {
            mix(c, WHITE, 0.55)
        } else if down > 0.68 {
            c.map(|c| 0.80 * c)
        } else {
            c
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

    /// The frame's dashes are counted clockwise from the middle of the top edge: a quarter of it ends in the middle of the
    /// right one.
    #[test]
    fn the_frame_is_counted_clockwise_from_the_top() {
        let at = |x: f64, y: f64| spot((x, y), (0.0, 0.0), 10.0, (1.0, 0.0)).round;
        assert!(at(0.01, -9.0) < 0.01);
        assert!((at(9.0, 0.0) - 0.25).abs() < 1e-9);
        assert!((at(0.0, 9.0) - 0.5).abs() < 1e-9);
        assert!((at(-9.0, 0.0) - 0.75).abs() < 1e-9);
        assert!(at(-0.01, -9.0) > 0.99);
    }
}
