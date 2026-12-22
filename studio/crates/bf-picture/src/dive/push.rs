//! What every push shows, whatever power or special made it (the most common moment of a fight): before it, the squares
//! it will go through light up one after the other in the mover's ring colour ([`path`]); on the one, a white-hot
//! contact between striker and struck that blooms, an impact star, sparks along the push, a light in the mover's colour
//! and dust round the pushed fighter's foot ([`contact`]); then the skid: speed lines behind it and light on the boards
//! as it slides ([`skid`]), and a flash on the LED wall's foot when it slides into it. A push of a teammate is red all
//! through (CO2). The scrape it leaves in the boards is a floor mark ([`super::floor`]).

use bf_stagedive::kit::{Form, Shape};
use bf_stagedive::stage::Sq;

use super::fighters::FRIENDLY;
use super::fx::{Fx, MID, STAR_S, WHITE, angle, dist, eo, polar, seg, up};
use super::geo::Geo;
use super::pen::mix;
use super::powers::{Hit, Play, Scene, Strike, links, reached};
use crate::camera::V3;

/// How long before a push its path starts to light up, seconds.
const PATH_S: f64 = 0.55;
/// The most fighters a strike pushes at once with a full contact each; past it each is smaller.
const FULL: usize = 2;

/// Everything a strike's pushes show at `t`.
pub(super) fn draw(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, t: f64) {
    // the specials that are not pushes one by one keep their aim to themselves
    let aims = p.special.is_none_or(|sp| {
        matches!(
            sp.form,
            Form::TwoPushes | Form::ThreePushes | Form::ManyPushes | Form::Guard | Form::Freeze | Form::Giant
        )
    });
    if aims {
        path(fx, scene, p, s, s.age(t, PATH_S));
    }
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
    let size = if s.hits.len() > FULL { 0.72 } else { 1.0 };
    for h in &s.hits {
        let col = colour(scene, p, h);
        let from = blow_from(scene, s, h);
        contact(fx, scene, h, from, col, age, size);
        skid(fx, scene, h, col, age, t);
    }
    // every ball that hands the push on to the next one
    let chained = p
        .special
        .map_or(shape(p) == Some(Shape::Chain), |sp| sp.form == Form::Chain);
    if chained {
        let row = links(s);
        for (i, q) in row.iter().enumerate().take(row.len().saturating_sub(1)) {
            handed_on(fx, scene, *q, scene.ring(p.who), age, i as u64);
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

/// The angle over the floor the blow on `h` goes: the way it was sent, else away from the mover.
fn blow_from(scene: &Scene, s: &Strike, h: &Hit) -> f64 {
    match h.dir {
        Some(d) => scene.ang(d),
        None => angle(scene.at(s.from), scene.at(h.at)),
    }
}

/// The squares a strike's pushes go through, in the order they light up, each with whether a teammate is pushed there:
/// from the mover's square to whoever it hits (for the strikes along a line), then on to where the push leaves it.
pub(super) fn squares(p: &Play, s: &Strike) -> Vec<(Sq, bool)> {
    let lined = matches!(
        shape(p),
        Some(Shape::Shove | Shape::Pierce | Shape::Fan | Shape::Chain | Shape::Hook)
    );
    let mut out: Vec<(Sq, bool)> = Vec::new();
    let mut add = |q: Sq, friendly: bool| match out.iter_mut().find(|o| o.0 == q) {
        Some(o) => o.1 |= friendly,
        None => out.push((q, friendly)),
    };
    for h in &s.hits {
        if lined {
            for q in reached(s.from, h.at) {
                add(q, false);
            }
        }
        for &q in &h.path {
            add(q, h.friendly);
        }
    }
    out
}

/// The path lighting up before the strike, square by square, the last as it lands, and going out after it.
fn path(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, age: f64) {
    if !(-PATH_S..0.3).contains(&age) {
        return;
    }
    let all = squares(p, s);
    let n = all.len() as f64;
    let out = 1.0 - seg(age, 0.0, 0.3);
    for (i, &(q, friendly)) in all.iter().enumerate() {
        let on = -PATH_S + 0.05 + (PATH_S - 0.05) * i as f64 / n;
        let u = seg(age, on, on + 0.09);
        if u <= 0.0 {
            continue;
        }
        let col = if friendly { FRIENDLY } else { scene.ring(p.who) };
        // it comes up bright and settles
        let k = u * (0.62 + 0.55 * (1.0 - seg(age, on, on + 0.22))) * out * out;
        fx.square(q, col, k);
        let (x, y) = scene.at(q);
        let mut pen = fx.light();
        let half = Geo::SQ / 2.0 - 5.0;
        for (a, b) in [
            ((-1.0, -1.0), (1.0, -1.0)),
            ((1.0, -1.0), (1.0, 1.0)),
            ((1.0, 1.0), (-1.0, 1.0)),
            ((-1.0, 1.0), (-1.0, -1.0)),
        ] {
            let at = |c: (f64, f64)| (x + c.0 * half, y + c.1 * half);
            pen.line(at(a), at(b), 2.4, mix(col, WHITE, 0.25), 0.45 * k);
        }
    }
}

/// The blow on `h`: the flash between striker and struck, the star, the sparks, the light and the dust.
fn contact(fx: &mut Fx, scene: &Scene, h: &Hit, way: f64, col: V3, age: f64, size: f64) {
    let foot = scene.at(h.at);
    let seed = h.who as u64 * 7 + (h.at.c as u64) * 13 + h.at.r as u64;
    let at = up(polar(foot, way, -MID * 0.98), MID * 1.05);
    fx.star(at, 62.0 * size, col, age, seed);
    // the white-hot point, blooming past the star and cooling into the colour
    let hot = 1.0 - seg(age, 0.03, 0.22);
    if hot > 0.0 {
        fx.glow(at, 34.0 * size, WHITE, 0.55 * hot * hot);
        fx.glow(at, 96.0 * size, col, 0.36 * hot);
    }
    fx.flash(at, col, 1.5 * size, 84.0, age);
    fx.embers(
        at,
        way,
        age,
        0.55,
        (15.0 * size) as u64,
        330.0,
        mix(col, [255.0, 214.0, 120.0], 0.45),
        seed,
    );
    // its colour on the boards and the dust round the foot it slides on
    fx.pool(foot, 104.0 * size, col, 0.9 * (1.0 - seg(age, 0.02, 0.34)));
    fx.dust(foot, 62.0 * size, seg(age, 0.02, 0.55), seed);
}

/// A ball that hands the push on without going itself: a small flash and star where the two touch.
fn handed_on(fx: &mut Fx, scene: &Scene, q: Sq, col: V3, age: f64, i: u64) {
    let at = up(scene.at(q), MID * 1.3);
    let age = age - 0.02 * i as f64;
    fx.star(at, 36.0, col, age, 31 + i);
    if (0.0..0.2).contains(&age) {
        fx.glow(at, 40.0, mix(col, WHITE, 0.6), 0.8 * (1.0 - age / 0.2));
    }
    fx.flash(at, col, 1.4, 70.0, age);
}

/// The pushed fighter sliding: light on the boards behind it, speed lines while it is fast, dust as it brakes, and the
/// flash at the LED wall's foot when it slides into it.
fn skid(fx: &mut Fx, scene: &Scene, h: &Hit, col: V3, age: f64, t: f64) {
    let start = scene.at(h.at);
    let Some(((x, y, z), r)) = scene.fighters.ball3(h.who, t) else {
        return;
    };
    // (through the air or over the edge it leaves no skid)
    if h.path.len() + usize::from(h.out) < 2 || (z - r).abs() > 2.0 {
        return;
    }
    let now = (x, y);
    let gone = dist(start, now);
    if gone < 6.0 {
        return;
    }
    let way = angle(start, now);
    fx.lane(start, now, 76.0, col, 1.0 - seg(age, 0.12, 0.6));
    let was = scene.ball(h.who, t - 1.0 / 30.0, start);
    let fast = (dist(was, now) / 16.0).min(1.0);
    if fast > 0.1 && age > 0.0 {
        fx.streaks(up(now, MID), way, (34.0 + gone * 0.55).min(150.0), 34.0, col, fast);
    }
    // it scuffs up dust all the way
    let seed = h.who as u64 * 5 + 3;
    for i in 0..5u32 {
        let d = 34.0 * f64::from(i) + 16.0;
        if d < gone {
            let u = seg(age, 0.03 + 0.03 * f64::from(i), 0.5 + 0.04 * f64::from(i));
            let side = if i % 2 == 0 { 22.0 } else { -22.0 };
            let at = polar(polar(start, way, d), way + bf_core::dmath::PI / 2.0, side);
            if u > 0.0 {
                fx.puff(up(at, 8.0 + 8.0 * u), 19.0, super::fx::DUST, u, seed + u64::from(i));
            }
        }
    }
    if h.wall {
        let bonk = age - h.slide;
        let at = up((x, 0.0), MID);
        fx.star(at, 46.0, WHITE, bonk, seed);
        if (0.0..0.35).contains(&bonk) {
            let left = 1.0 - bonk / 0.35;
            fx.glow(at, 110.0, mix(WALL_LIGHT, WHITE, 0.4 * left), 0.8 * left);
            fx.embers(at, bf_core::dmath::PI / 2.0, bonk, 0.35, 10, 240.0, WALL_LIGHT, seed);
            fx.pool((x, 20.0), 120.0 * eo(0.4 + bonk), WALL_LIGHT, left);
        }
        fx.flash((x, 24.0, 70.0), WALL_LIGHT, 3.0, 120.0, bonk);
    }
}

/// The light of the LED wall's cells as a fighter hits them.
const WALL_LIGHT: V3 = [120.0, 236.0, 255.0];

/// The star is gone before the pushed ball has left it behind.
const _: () = assert!(STAR_S < 0.2);
