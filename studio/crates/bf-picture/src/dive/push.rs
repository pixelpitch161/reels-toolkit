//! What every push shows, whatever power or special made it (the most common moment of a fight): on the one, a white-hot
//! contact between striker and struck that blooms, an impact star, sparks along the push, a light in the mover's colour
//! and dust round the pushed fighter's foot ([`contact`]); then the skid: speed lines behind it and light on the boards
//! as it slides ([`skid`]), and a flash on the LED wall's foot when it slides into it. A push of a teammate is red all
//! through (CO2). The scrape it leaves in the boards is a floor mark ([`super::floor`]). Nothing shows where a push will
//! go before it lands: the viewer sees only the mover's own wind-up (the design's IA4).

use bf_core::dmath;
use bf_stagedive::kit::{Form, Shape};
use bf_stagedive::stage::Sq;

use super::air::P3;
use super::fighters::FRIENDLY;
use super::fx::{Fx, MID, STAR_S, WHITE, angle, behind, dist, eo, polar, seg, up};
use super::geo::Geo;
use super::pen::mix;
use super::powers::{Hit, Play, Scene, Strike, links};
use crate::camera::V3;

/// How long a blow lights the boards round whom it struck, seconds.
const LIT_S: f64 = 0.34;
/// How big the contact on each of `n` fighters struck at once is: their stars never hide who stands between them.
fn share(n: usize) -> f64 {
    match n {
        0 | 1 => 1.0,
        2 => 0.8,
        _ => 0.66,
    }
}

/// Everything a strike's pushes show at `t` once it has landed.
pub(super) fn draw(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, t: f64) {
    let age = s.age(t, 0.0);
    if !(0.0..1.2).contains(&age) {
        return;
    }
    if s.hits.is_empty() && (!s.nobody || p.special.is_some()) {
        // it pushes no one: its weight comes down on its own foot
        let (me, ring) = (scene.at(s.from), scene.ring(p.who));
        fx.dust(me, 60.0, seg(age, 0.0, 0.4), 11);
        fx.flash(up(me, MID), ring, 0.8, 70.0, age);
    }
    for h in &s.hits {
        // (one the same strike has moved already is pushed on from where that brought it)
        let (col, age) = (colour(scene, p, h), age - h.after);
        // (one that stands fast under its guard has the glass's own star beside it)
        let size = share(s.hits.len()) * if h.len == 0 { 0.8 } else { 1.0 };
        contact(fx, scene, h, blow(scene, p, s, h), col, age, size);
        // (a thrown one is in the air over the boards)
        if s.thrown != Some(h.who) {
            skid(fx, scene, h, col, age, t);
        }
        if h.wall {
            bonk(fx, scene, h, age - h.slide);
        }
    }
    if let Some(b) = s.swap {
        // the two set off for each other's squares: light and dust where each stood
        let ring = scene.ring(p.who);
        let there = scene.ball(b, s.t - 1e-3, scene.at(s.from));
        for (at, seed) in [(scene.at(s.from), 5), (there, 6)] {
            fx.pool(at, 92.0, ring, 1.0 - seg(age, 0.0, 0.34));
            fx.flash(up(at, MID), ring, 0.9, 80.0, age);
            fx.dust(at, 66.0, seg(age, 0.0, 0.5), seed);
        }
    }
    // every ball that hands the push on to the next one
    let chained = p
        .special
        .map_or(shape(p) == Some(Shape::Chain), |sp| sp.form == Form::Chain);
    if chained {
        let row = links(s);
        for (i, q) in row.windows(2).enumerate() {
            // (onto one of its own side it is red, as any push of a teammate)
            let ring = scene.ring(p.who);
            let own = scene.on(q[1], s.t - 1e-3).is_some_and(|f| scene.ring(f) == ring);
            let col = if own { FRIENDLY } else { ring };
            handed_on(fx, (scene.at(q[0]), scene.at(q[1])), col, age, i as u64);
        }
    }
}

/// The shape of a play's own power.
fn shape(p: &Play) -> Option<Shape> {
    p.look.map(|l| l.motif.shape())
}

/// The colour a push of `h` is drawn in: the mover's ring colour, or red when it hits its own side.
fn colour(scene: &Scene, p: &Play, h: &Hit) -> V3 {
    if h.friendly { FRIENDLY } else { scene.ring(p.who) }
}

/// How far from the struck ball's middle a blow lands: between it and the striker, so the ball still reads.
const OFF: f64 = 54.0;

/// Where a blow going `way` over the floor lands on the ball standing at `foot`: beside it, and for the camera never
/// over its middle: low when it comes from the front, just over its top when it comes from behind.
pub(super) fn touch(foot: (f64, f64), way: f64) -> P3 {
    let s = dmath::sin(way);
    let h = MID * (1.05 + if s < 0.0 { 0.75 } else { 0.2 } * s);
    up(polar(foot, way, -OFF), h)
}

/// The star of a blow going `way` on the ball at `foot`: its middle and how many times its size. It stands at the
/// [`touch`]; straight away from the camera with the striker (at `from`) in the square before it, that is behind the
/// striker's ball, so it breaks out round the struck ball from behind it.
fn star_at(foot: (f64, f64), way: f64, from: (f64, f64)) -> (P3, f64) {
    if dmath::sin(way) < -0.9 && dist(from, foot) < 1.3 * Geo::SQ {
        // (far enough that the ball is still before it as it goes)
        return (behind(up(foot, MID * 1.35), 56.0), 1.75);
    }
    (touch(foot, way), 1.0)
}

/// Where a blow lands, the way over the floor it goes, and its star ([`star_at`]).
#[derive(Clone, Copy)]
struct Blow {
    at: P3,
    way: f64,
    star: (P3, f64),
}

/// Where the blow on `h` lands and the way it goes: the way it was sent, else away from the mover, or from the marked
/// square beside it that something fell on. Whoever stands on that one is hit from above.
fn blow(scene: &Scene, p: &Play, s: &Strike, h: &Hit) -> Blow {
    let near = |q: &Sq| (q.c - h.at.c).abs().max((q.r - h.at.r).abs()) <= 1;
    let fell = p.marked.iter().copied().find(near);
    let foot = scene.at(h.at);
    let from = scene.at(fell.unwrap_or(s.from));
    let way = match h.dir {
        Some(d) => scene.ang(d),
        None => angle(from, foot),
    };
    if fell == Some(h.at) {
        let at = up(foot, MID + OFF * std::f64::consts::SQRT_2);
        return Blow {
            at,
            way,
            star: (at, 1.0),
        };
    }
    Blow {
        at: touch(foot, way),
        way,
        star: star_at(foot, way, from),
    }
}

/// The blow `b` on `h`: the flash between striker and struck, the star, the sparks, the light and the dust.
fn contact(fx: &mut Fx, scene: &Scene, h: &Hit, b: Blow, col: V3, age: f64, size: f64) {
    if age < 0.0 {
        return;
    }
    let (at, foot) = (b.at, scene.at(h.at));
    let seed = h.who as u64 * 7 + (h.at.c as u64) * 13 + h.at.r as u64;
    fx.star(b.star.0, 50.0 * size * b.star.1, col, age, seed);
    // the white-hot point, blooming past the star and cooling into the colour
    let hot = 1.0 - seg(age, 0.03, 0.22);
    if hot > 0.0 {
        fx.glow(at, 26.0 * size, WHITE, 0.28 * hot * hot);
        fx.glow(at, 46.0 * size, col, 0.30 * hot);
    }
    fx.flash(at, col, 1.2 * size, 84.0, age);
    fx.embers(
        at,
        b.way,
        age,
        0.55,
        (15.0 * size) as u64,
        330.0,
        mix(col, [255.0, 214.0, 120.0], 0.45),
        seed,
    );
    // its colour on the boards and the dust round the foot it slides on
    fx.pool(foot, 104.0 * size, col, 0.9 * (1.0 - seg(age, 0.02, LIT_S)));
    fx.dust(foot, 62.0 * size, seg(age, 0.02, 0.55), seed);
}

/// A ball that hands the push on without going itself: a small flash and star where it touches the next one (`from` and
/// `to` the two balls' floor points).
fn handed_on(fx: &mut Fx, (from, to): ((f64, f64), (f64, f64)), col: V3, age: f64, i: u64) {
    let way = angle(from, to);
    let (at, (star, k)) = (touch(to, way), star_at(to, way, from));
    let age = age - 0.02 * i as f64;
    fx.star(star, 36.0 * k, col, age, 31 + i);
    if (0.0..0.2).contains(&age) {
        fx.glow(at, 30.0, mix(col, WHITE, 0.6), 0.6 * (1.0 - age / 0.2));
    }
    fx.flash(at, col, 1.4, 70.0, age);
}

/// The pushed fighter sliding: light on the boards behind it, speed lines while it is fast and on them, dust as it brakes.
/// All of it stays where this blow drove it, as far as its last square (or the edge it went over), whatever moves it on.
fn skid(fx: &mut Fx, scene: &Scene, h: &Hit, col: V3, age: f64, t: f64) {
    if age < 0.0 {
        return;
    }
    let start = scene.at(h.at);
    let mut end = scene.at(h.path.last().copied().unwrap_or(h.at));
    if let Some(d) = h.dir.filter(|_| h.out) {
        end = polar(end, scene.ang(d), 0.5 * Geo::SQ);
    }
    let (way, far) = (angle(start, end), dist(start, end));
    let blow_ends = t - age + h.slide;
    // where it is on that way while the blow drives it, and then where the blow left it
    let at = |t: f64| {
        let t = t.min(blow_ends);
        dist(start, scene.ball(h.who, t, end)).min(far)
    };
    let gone = at(t);
    if gone < 6.0 {
        return;
    }
    let now = polar(start, way, gone);
    fx.lane(start, now, 76.0, col, 1.0 - seg(age, 0.12, 0.6));
    let low = scene
        .fighters
        .ball3(h.who, t)
        .is_some_and(|((_, _, z), r)| (z - r).abs() <= 2.0);
    let fast = ((gone - at(t - 1.0 / 30.0)) / 16.0).min(1.0);
    if fast > 0.1 && age > 0.0 && low {
        fx.streaks(up(now, MID), way, (34.0 + gone * 0.55).min(150.0), 34.0, col, fast);
    }
    // it scuffs up dust all the way
    let seed = seed_of(h);
    for i in 0..5u32 {
        let d = 34.0 * f64::from(i) + 16.0;
        if d < gone {
            let u = seg(age, 0.03 + 0.03 * f64::from(i), 0.5 + 0.04 * f64::from(i));
            let side = if i % 2 == 0 { 22.0 } else { -22.0 };
            let at = polar(polar(start, way, d), way + dmath::PI / 2.0, side);
            if u > 0.0 {
                fx.puff(up(at, 8.0 + 8.0 * u), 19.0, super::fx::DUST, u, seed + u64::from(i));
            }
        }
    }
}

/// The flash at the LED wall's foot as a pushed fighter slides into it, `bonk` seconds ago, or is pressed to it where it
/// stands.
fn bonk(fx: &mut Fx, scene: &Scene, h: &Hit, bonk: f64) {
    let (x, _) = scene.at(h.path.last().copied().unwrap_or(h.at));
    let (at, seed) = (up((x, 0.0), MID), seed_of(h));
    fx.star(behind(at, -6.0), 46.0, WHITE, bonk, seed);
    if (0.0..0.35).contains(&bonk) {
        let left = 1.0 - bonk / 0.35;
        fx.glow(at, 110.0, mix(WALL_LIGHT, WHITE, 0.4 * left), 0.8 * left);
        fx.embers(at, dmath::PI / 2.0, bonk, 0.35, 10, 240.0, WALL_LIGHT, seed);
        fx.pool((x, 20.0), 120.0 * eo(0.4 + bonk), WALL_LIGHT, left);
    }
    fx.flash((x, 24.0, 70.0), WALL_LIGHT, 3.0, 120.0, bonk);
}

/// The seed of what a blow on `h` throws about.
fn seed_of(h: &Hit) -> u64 {
    h.who as u64 * 5 + 3
}

/// The light of the LED wall's cells as a fighter hits them.
const WALL_LIGHT: V3 = [120.0, 236.0, 255.0];

/// The star is gone before the pushed ball has left it behind.
const _: () = assert!(STAR_S < 0.2);
