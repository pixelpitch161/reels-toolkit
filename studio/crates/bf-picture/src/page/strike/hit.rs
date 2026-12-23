//! What every hit has in common, whatever threw it, drawn once for every show ([`land`]): on the hit an impact star
//! between striker and struck, a jagged splash of light and a shock ring on the page, the struck ball driven back,
//! squashed and flashing; then sparks and scraps of paper along the blow, dust round the ball, the ring running out and
//! the ball swinging back. A hit on a ball of the shooter's own side is red all through.
//!
//! An [`Act`](super::Act) says how much of each its hits have ([`Hit`]): all of it, less of it, or none where the show
//! draws the whole of it itself.

use super::air::{INK, WHITE, hex, mix};
use super::fx::{FRIENDLY, Fx, Pose, SCRAP, torn, up};
use super::geom::{P, PI, TAU, bump, ei, eo, fade, off, polar, ring, rnd, seg, sin};
use super::scene::Blow;
use super::{LOW, MID, Place, Strike};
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
        // (one from above stands behind the ball, its spikes all round it)
        let (big, h) = match (b.popped, b.above) {
            (true, _) => (2.1, MID + 0.6),
            (false, true) => (2.5, LOW),
            (false, false) => (1.45, MID + 0.6),
        };
        fx.star(up(touch, h), big * size * hit.star, col, age, seed);
    }
    if hit.light > 0.0 {
        let k = hit.light;
        // on the page: a jagged splash of light that is gone at once, and the ring that runs out
        fx.splat(
            polar(b.at, b.way, 0.25),
            (2.9 + 0.5 * eo(age / 0.2)) * size * k.min(1.3).sqrt(),
            mix(col, WHITE, 0.15),
            0.95 * fade(age, 0.28),
            seed + 1,
        );
        fx.shock(b.at, 3.3 * size * k.min(1.4).sqrt(), seg(age, -0.02, 0.42), col);
        fx.flash(up(touch, 1.9), col, 1.5 * size * k, 2.7, age);
        let hot = 1.0 - seg(age, 0.03, 0.2);
        fx.glow(up(touch, MID), 1.1 * size, col, 0.24 * k * hot);
    }
    // (thrown after the held moment: until then they would all lie on one spot)
    if hit.sparks > 0.0 && age > 0.02 {
        // (to both sides and back, clear of the ball)
        let n = (8.0 * size * hit.sparks) as u64;
        let warm = mix(col, hex(0xffd678), 0.4);
        for side in [-1.75, 1.75] {
            let way = (!b.above).then_some(b.way + side);
            fx.embers(
                up(touch, MID),
                way,
                age,
                0.5,
                n,
                11.0 * size,
                warm,
                seed + (side > 0.0) as u64,
            );
        }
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

/// The wind-up every special shares: strength gathers in the shooter through the aim bar. On each beat a ring closes in
/// on it, sparks race in from all round, scraps of paper lift off the page and hang there, and the page takes the light
/// of `col`. `k` is how strong it is (about 0.6 for LV2, 0.8 for LV3, 1 for the LOW), `until` the beat it lets go.
pub fn charge(fx: &mut Fx, s: &Strike, col: V3, k: f64, until: f64) {
    let gone = seg(s.b, until, until + 0.35);
    if s.b >= until + 0.35 || s.b < -4.0 {
        return;
    }
    let grown = seg(s.b, -4.0, until);
    let left = 1.0 - gone;
    fx.pool(
        s.me,
        (2.2 + 2.2 * grown) * (0.8 + 0.4 * k),
        col,
        0.85 * k * (0.35 + 0.65 * grown) * left,
    );
    fx.lit(up(s.me, 2.6), col, 0.9 * k * grown * left, 3.6);
    let whole = s.b.floor();
    if s.b < until {
        // the beat's ring, closing fast and biting on the ball as the next one falls
        let u = s.b - whole;
        let r = 1.25 + (2.4 + 1.6 * k) * (1.0 - eo(u));
        fx.ring3(up(s.me, LOW), r, 0.14 + 0.2 * k * u, col, (0.35 + 1.3 * u).min(1.0));
    }
    for i in 0..(5.0 + 7.0 * k) as u64 {
        // sparks racing in, each on its own time
        let own = s.b * 1.6 + 3.0 * rnd(s.seed, i);
        let (n, u) = (own.floor() as i64 as u64, own - own.floor());
        let an = rnd(s.seed + n, 20 + i) * TAU;
        let (r0, r1) = (4.6 - 3.4 * ei(u), 4.6 - 3.4 * ei((u + 0.16).min(1.0)));
        if s.b < until && r0 - r1 > 0.05 {
            let (p, q) = (polar(s.me, an, r0 + 0.5), polar(s.me, an + 0.1, r1));
            fx.trail(MID + 0.4, &[p, q], 0.2 + 0.1 * k, mix(col, WHITE, 0.4), 1.0);
        }
    }
    for i in 0..(4.0 + 5.0 * k) as u64 {
        // scraps hanging in the air, let fall as it lets go
        let an = (i as f64 + 0.6 * rnd(s.seed, 40 + i)) * TAU / (4.0 + 5.0 * k).floor();
        let out = 1.7 + 1.5 * rnd(s.seed, 50 + i);
        let h = (0.2 + (1.2 + 2.6 * rnd(s.seed, 60 + i)) * eo(grown * 1.2)) * left;
        let bob = 0.14 * sin(s.t * 3.0 + i as f64 * 2.0);
        let r = 0.22 + 0.14 * rnd(s.seed, 70 + i);
        let place = Place::facing(up(polar(s.me, an, out + bob), h), s.t * 0.8 + i as f64);
        fx.tool(torn(place, r, SCRAP, s.seed + i));
    }
}
