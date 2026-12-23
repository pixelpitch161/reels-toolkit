//! What every hit has in common, whatever threw it, drawn once for every show ([`land`]): on the hit an impact star
//! between striker and struck, a jagged splash of light and a shock ring on the page, the struck ball driven back,
//! squashed and flashing; then sparks and scraps of paper along the blow, dust round the ball, the ring running out and
//! the ball swinging back. A hit on a ball of the shooter's own side is red all through.
//!
//! An [`Act`](super::Act) says how much of each its hits have ([`Hit`]): all of it, less of it, or none where the show
//! draws the whole of it itself.

use super::air::{INK, WHITE, hex, mix};
use super::fx::{FRIENDLY, Fx, Pose, SCRAP, up};
use super::geom::{P, PI, bump, eo, fade, off, polar, ring, seg};
use super::scene::Blow;
use super::{MID, Strike};
use crate::camera::V3;

/// How a show's hits look: how much of each part of the shared hit they have (1 is the shared hit's own).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// The impact star's size.
    pub star: f64,
    /// The light it throws, its splash on the page and its shock ring.
    pub light: f64,
    /// How many sparks fly.
    pub sparks: f64,
    /// How much dust and how many scraps of paper it throws up.
    pub dust: f64,
    /// How far the struck ball is driven, squashed and whitened.
    pub jolt: f64,
    /// Its colour, where it is not the shooter's side's.
    pub col: Option<V3>,
}

impl Hit {
    /// All of it.
    pub const FULL: Hit = Hit {
        star: 1.0,
        light: 1.0,
        sparks: 1.0,
        dust: 1.0,
        jolt: 1.0,
        col: None,
    };
    /// Less of it, for a show whose own impact fills the place: no star, half the light, the ball's jolt.
    pub const SOFT: Hit = Hit {
        star: 0.0,
        light: 0.5,
        sparks: 0.6,
        dust: 0.6,
        jolt: 1.0,
        col: None,
    };
    /// Only the ball's jolt.
    pub const JOLT: Hit = Hit {
        star: 0.0,
        light: 0.0,
        sparks: 0.0,
        dust: 0.0,
        jolt: 1.0,
        col: None,
    };
    /// None of it: the show draws its hits whole.
    pub const NONE: Hit = Hit { jolt: 0.0, ..Hit::JOLT };

    /// The same in the colour `col`.
    pub const fn in_col(mut self, col: V3) -> Hit {
        self.col = Some(col);
        self
    }
}

/// The colour a blow of the strike `s` is drawn in: red for one on its own side, else `own`, else the side's.
pub fn colour(s: &Strike, b: &Blow, own: Option<V3>) -> V3 {
    if b.friendly { FRIENDLY } else { own.unwrap_or(s.col) }
}

/// How long the shared hit shows after it lands, seconds.
pub(super) const LASTS_S: f64 = 1.1;

/// The shared hit of the blow `b` as much as `hit` says, from its landing on.
pub fn land(fx: &mut Fx, s: &Strike, b: &Blow, hit: &Hit) {
    let age = b.age;
    if !(0.0..LASTS_S).contains(&age) {
        return;
    }
    let col = colour(s, b, hit.col);
    // several at once are each a little smaller, so their stars never hide who stands between them
    let at_once = s.blows.iter().filter(|o| o.slot == b.slot).count();
    let size = b.force.sqrt().min(1.2)
        * match at_once {
            0 | 1 => 1.0,
            2 => 0.88,
            _ => 0.76,
        };
    let seed = s.seed ^ (b.ball as u64 * 97 + b.i as u64 * 13);
    let touch = if b.popped || b.above {
        b.at
    } else {
        polar(b.at, b.way, -1.12)
    };
    if hit.star > 0.0 {
        let big = if b.popped { 2.1 } else { 1.45 };
        fx.star(up(touch, MID + 0.6), big * size * hit.star, col, age, seed);
    }
    if hit.light > 0.0 {
        let k = hit.light;
        // on the page: a jagged splash of light that is gone at once, and the ring that runs out
        fx.splat(
            polar(b.at, b.way, 0.25),
            (2.3 + 0.5 * eo(age / 0.2)) * size * k.min(1.3).sqrt(),
            mix(col, WHITE, 0.15),
            0.95 * fade(age, 0.26),
            seed + 1,
        );
        fx.shock(
            b.at,
            3.3 * size * k.min(1.4).sqrt(),
            0.22 + seg(age, 0.0, 0.42) * 0.78,
            col,
        );
        fx.flash(up(touch, 1.9), col, 1.5 * size * k, 2.7, age);
        let hot = 1.0 - seg(age, 0.03, 0.2);
        fx.glow(up(touch, MID), 1.1 * size, col, 0.24 * k * hot);
    }
    if hit.sparks > 0.0 {
        let way = (!b.above).then_some(b.way);
        let n = (13.0 * size * hit.sparks) as u64;
        let warm = mix(col, hex(0xffd678), 0.4);
        fx.embers(up(touch, MID), way, age, 0.5, n, 9.0 * size, warm, seed + 2);
    }
    if hit.dust > 0.0 {
        let k = size * hit.dust.sqrt();
        fx.dust(b.at, 1.65 * k, seg(age, 0.0, 0.6), seed + 3);
        fx.scraps(up(b.at, 0.4), age, 0.75, (7.0 * hit.dust) as u64, 7.5, SCRAP, seed + 4);
    }
    if hit.jolt > 0.0 && !b.popped && !b.shielded {
        fx.pose(b.ball, jolt(b, age, size * hit.jolt));
    }
}

/// A ball driven back by the blow `b`, `k` as hard, `age` seconds ago: squashed flat against it at the hit, thrown
/// back the way it was driven, then swinging to rest.
pub fn jolt(b: &Blow, age: f64, k: f64) -> Pose {
    let away = 0.26 + 0.32 * bump(seg(age, 0.0, 0.26) * 0.5 + 0.25) - 0.22;
    let back = 1.0 - eo(seg(age, 0.1, 0.42));
    let swing = 0.10 * ring(age - 0.16, 3.6, 0.7);
    let on = k * (away * back + swing);
    let p = off((0.0, 0.0), b.way, on, 0.0);
    // (from above it is pressed into the page and springs up again)
    let press = if b.above { -0.10 } else { 0.0 };
    let hard = fade(age, 0.22);
    Pose {
        off: if b.above { (0.0, 0.0) } else { p },
        size: 1.0 + k * (press * hard + 0.07 * ring(age, 4.0, 0.5)),
        squash: k * (-0.26 * hard + 0.14 * ring(age - 0.02, 5.0, 0.55)),
        way: b.way,
        roll: k * 16.0 * ring(age, 2.6, 0.9) * if (b.way.rem_euclid(PI)) < PI / 2.0 { 1.0 } else { -1.0 },
        white: 0.62 * k.min(1.0) * fade(age, 0.17),
        glow: 0.0,
        lift: 0.0,
    }
}

/// The ring of dust and torn paper a heavy thing throws up where it comes down at `at`, `r` balls out: for a show
/// whose weight lands on the bare page. `age` seconds after.
pub fn thud(fx: &mut Fx, at: P, r: f64, age: f64, seed: u64) {
    if !(0.0..LASTS_S).contains(&age) {
        return;
    }
    fx.shock(at, r, 0.2 + 0.8 * seg(age, 0.0, 0.45), mix(SCRAP, INK, 0.15));
    fx.dust(at, 0.62 * r, seg(age, 0.0, 0.7), seed);
    fx.scraps(up(at, 0.3), age, 0.9, (5.0 * r) as u64, 5.0 + 1.6 * r, SCRAP, seed + 1);
}
