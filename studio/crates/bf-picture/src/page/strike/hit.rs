//! What every hit has in common, whatever threw it, drawn once for every show ([`land`]), on two clocks. While the
//! picture stands still on the one, the blow itself plays: an impact star opens between striker and struck, under the
//! ball, and breaks up into flying slivers; the struck ball is pressed flat, white along its edge, and trembles; the
//! light falls on the page. As the picture lets go: the ball is knocked back and swings to rest, chips of its glass fly
//! on, the shock ring runs out over the page and the paper shivers under it, dust rolls off.
//!
//! How big all this is goes by how much of a ball the blow takes ([`Size`]) and by the special that dealt it. A hit on
//! a ball of the shooter's own side is red all through. An [`Act`](super::Act) says how much of each part its hits have
//! ([`Hit`]): all of it, less of it, or none where the show draws the whole of it itself.

use bf_core::dmath;

use super::air::{INK, WHITE, hex, mix};
use super::fx::{DUST, FRIENDLY, Fx, Pose, SCRAP, torn, up};
use super::geom::{P, PI, TAU, bump, ei, eo, fade, off, polar, ring, rnd, seg, sin};
use super::scene::{Blow, On, Shot, Size};
use super::{LOW, MID, Place, Strike};
use crate::camera::V3;
use bf_barfight::kit::Level;

/// How a show's hits look: how much of each part of the shared hit they have (1 is the shared hit's own).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// The impact star's size.
    pub star: f64,
    /// The light on the page and the shock ring.
    pub light: f64,
    /// How many chips of the struck ball's glass fly.
    pub chips: f64,
    /// How much dust it throws up.
    pub dust: f64,
    /// How far the struck ball is pressed, knocked back and whitened.
    pub jolt: f64,
    /// Its colour, where it is not the shooter's side's.
    pub col: Option<V3>,
}

impl Hit {
    /// All of it.
    pub const FULL: Hit = Hit {
        star: 1.0,
        light: 1.0,
        chips: 1.0,
        dust: 1.0,
        jolt: 1.0,
        col: None,
    };
    /// Less of it, for a show whose own impact fills the place: no star, half the light, all of the ball's jolt.
    pub const SOFT: Hit = Hit {
        star: 0.0,
        light: 0.5,
        chips: 0.6,
        dust: 0.6,
        jolt: 1.0,
        col: None,
    };
    /// Only the ball's jolt.
    pub const JOLT: Hit = Hit {
        star: 0.0,
        light: 0.0,
        chips: 0.0,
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

/// The ink a struck note spills.
const SPILT: V3 = hex(0x2b2440);

/// How long the shared hit shows after it lands, seconds.
pub(super) const LASTS_S: f64 = 1.1;

/// By how much of a ball the blow takes: the star's size in balls when something flew at the ball, and when it came
/// from above; how far the shock ring runs; how far the ball is knocked; how many chips and puffs fly.
const STARS: [f64; 3] = [1.0, 1.45, 1.9];
const ABOVE: [f64; 3] = [1.9, 2.2, 2.6];
const RINGS: [f64; 3] = [2.3, 3.4, 4.6];
const KNOCKS: [f64; 3] = [0.16, 0.36, 0.50];
const CHIPS: [f64; 3] = [2.0, 5.0, 9.0];
const PUFFS: [f64; 3] = [1.0, 2.0, 4.0];

/// The shared hit of the blow `b` as much as `hit` says, from its landing on.
pub fn land(fx: &mut Fx, s: &Strike, b: &Blow, hit: &Hit) {
    if !b.landed() || b.age >= LASTS_S {
        return;
    }
    let col = colour(s, b, hit.col);
    // several at once are each a little smaller, so their stars never hide who stands between them
    let share = match s.blows.iter().filter(|o| o.slot == b.slot).count() {
        0 | 1 => 1.0,
        2 => 0.85,
        _ => 0.7,
    };
    let (size, special) = weight(s, b);
    let k = share * special;
    let seed = s.seed ^ (b.ball as u64 * 97 + b.i as u64 * 13);
    let round = b.popped || b.above;
    let star = if round { ABOVE[size] } else { STARS[size] } * k * hit.star;
    // it opens beside the ball it strikes; one from above, all round it
    let touch = if round {
        b.at
    } else {
        polar(b.at, b.way, -(0.62 + 0.42 * star))
    };
    if star > 0.0 {
        fx.star(up(touch, LOW), star, col, b.now, seed);
    }
    if hit.light > 0.0 {
        let far = RINGS[size] * k * hit.light.min(1.4).sqrt();
        fx.flash(
            up(touch, 1.9),
            col,
            2.2 * (0.6 + 0.3 * size as f64) * hit.light,
            far,
            b.now,
        );
        fx.shock(b.at, far, seg(b.age, 0.0, 0.34), col);
        if size == 2 {
            fx.shock(b.at, 0.62 * far, seg(b.age, 0.05, 0.36), col);
        }
        // (the paper shivers under it)
        let run = seg(b.age, 0.0, 0.4);
        if size > 0 && run < 1.0 {
            fx.ripple(b.at, 1.0 + far * eo(run), 0.8, 1.6, 0.16 * (1.0 - run));
        }
    }
    if hit.dust > 0.0 {
        // rolling off to both sides of where it landed
        let n = (PUFFS[size] * hit.dust).round() as u64;
        for i in 0..n {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let an = b.way + PI + side * (1.15 + 0.5 * (i / 2) as f64 + 0.3 * rnd(seed, 30 + i));
            let u = seg(b.age, -0.06, 0.5 + 0.12 * rnd(seed, 40 + i));
            let out = 1.05 + (0.7 + 0.5 * rnd(seed, 50 + i)) * eo(u);
            fx.puff(
                up(polar(b.at, an, out), 0.4),
                0.42 + 0.07 * size as f64,
                DUST,
                u,
                seed + i,
            );
        }
    }
    // (thrown as the picture lets go: until then they would all lie on one spot)
    if hit.chips > 0.0 && !b.shielded && b.age > 0.012 {
        let n = (CHIPS[size] * share * hit.chips).round() as u64;
        let far = up(polar(b.at, b.way, if b.above { 0.0 } else { 1.12 }), MID);
        let way = (!b.above).then_some(b.way);
        fx.chips(
            far,
            way,
            b.age,
            0.75,
            n,
            7.5 + 1.5 * size as f64,
            mix(b.glass, WHITE, 0.25),
            seed + 4,
        );
    }
    if hit.jolt > 0.0 && !b.popped && !b.shielded {
        fx.pose(b.ball, jolt(b, share * special.min(1.2) * hit.jolt));
    }
}

/// What a shot that a note stops does to the note, as much as `hit` says: the same blow, smaller, and in ink. It bursts
/// out of the note round the place and scraps of the paper fly.
pub(super) fn blocked(fx: &mut Fx, s: &Strike, shot: &Shot, hit: &Hit) {
    if shot.on != On::Note || !(0.0..LASTS_S).contains(&shot.age) {
        return;
    }
    let (age, now) = (shot.age, s.now - (s.age - shot.age));
    let (p, way) = shot.at(1.0);
    let k = 0.7 * special(s);
    let seed = s.seed ^ (shot.i as u64 * 131 + 77);
    if hit.star > 0.0 {
        fx.crown(up(p, LOW), 2.0 * k * hit.star, (now + 0.05) / 0.55, SPILT, seed);
        fx.star(up(p, LOW), 1.25 * k * hit.star, mix(SCRAP, INK, 0.3), now, seed + 1);
    }
    if hit.light > 0.0 {
        fx.flash(up(p, 1.9), hit.col.unwrap_or(s.col), 1.2 * hit.light, 2.4, now);
        fx.shock(p, 2.6 * k, seg(age, 0.0, 0.34), SPILT);
    }
    // (as the picture lets go)
    if age > 0.012 {
        let back = Some(way + PI);
        fx.splash(
            up(p, 0.6),
            back,
            age,
            0.55,
            (6.0 * hit.chips).round() as u64,
            6.5,
            SPILT,
            seed + 2,
        );
        fx.scraps(
            up(p, 0.5),
            age,
            0.7,
            (4.0 * hit.dust).round() as u64,
            5.5,
            SCRAP,
            seed + 3,
        );
    }
}

/// Which size of the shared hit the blow `b` of the strike `s` has, and how many times that a special makes it.
fn weight(s: &Strike, b: &Blow) -> (usize, f64) {
    // (a special never hits small)
    let size = if s.level.is_some() {
        b.size.max(Size::Middle)
    } else {
        b.size
    };
    (size as usize, special(s))
}

/// How many times as big as an ordinary attack's a special makes the shared hit.
fn special(s: &Strike) -> f64 {
    match s.level {
        None => 1.0,
        Some(Level::Lv2) => 1.05,
        Some(Level::Lv3) => 1.12,
        Some(Level::Low) => 1.25,
    }
}

/// The ball the blow `b` strikes, `k` as hard as its size says: pressed flat against it and trembling while the picture
/// stands still, then knocked back the way it was driven, over past its place again, and to rest within half a second. A
/// blow from above presses it into the page; then it springs up off it.
pub fn jolt(b: &Blow, k: f64) -> Pose {
    if !b.landed() {
        return Pose::REST;
    }
    let free = b.age;
    let far = KNOCKS[b.size as usize] * k;
    let held = free <= 0.0 && b.now >= 0.03;
    let shiver = match (held, (b.now * 30.0) as i64 % 2) {
        (false, _) => 0.0,
        (_, 0) => -0.08,
        _ => 0.08,
    };
    let press = k.min(1.3) * fade(free, 0.09);
    let swing = 1.9 * dmath::exp(-free / 0.11) * sin(TAU * free / 0.36);
    let white = 0.95 * k.min(1.0) * fade(b.now, 0.15);
    if b.above {
        return Pose {
            off: (shiver * 0.8, 0.0),
            size: 1.0 - 0.13 * press + 0.05 * k * ring(free - 0.34, 5.0, 0.3),
            lift: 1.3 * k.min(1.3) * bump(seg(free, 0.0, 0.34)),
            white,
            ..Pose::REST
        };
    }
    let turned = if (b.way.rem_euclid(PI)) < PI / 2.0 { 1.0 } else { -1.0 };
    Pose {
        off: off((0.0, 0.0), b.way, 0.13 * press + far * swing, shiver),
        squash: -0.17 * press + 0.12 * k * ring(free, 4.2, 0.4),
        way: b.way,
        roll: 15.0 * k * turned * swing / 1.2,
        white,
        ..Pose::REST
    }
}

/// The ring of dust and torn paper a heavy thing throws up where it comes down at `at`, `r` balls out: for a show
/// whose weight lands on the bare page. `age` seconds after.
pub fn thud(fx: &mut Fx, at: P, r: f64, age: f64, seed: u64) {
    if !(0.0..LASTS_S).contains(&age) {
        return;
    }
    fx.shock(at, r, 0.2 + 0.8 * seg(age, 0.0, 0.45), mix(SCRAP, INK, 0.15));
    fx.dust(at, 0.62 * r, seg(age, -0.03, 0.7), seed);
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
