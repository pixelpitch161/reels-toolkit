//! English Horn, the swan: black water at midnight, her reflection that strikes, a pedal boat that only goes in circles, a stage
//! that splits with somebody stretched across, and two stand-ins that are neither.

use super::prelude::*;

mod boat;
mod gap;
mod swan;
mod two;

use boat::{Boat, boat};
use swan::{SHADE, SWAN, Swan, feather, swan};

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => still_water(fx, s, p, b),
        Slot::Lv2 => boat_comes(fx, s, p, b),
        Slot::Lv3 => gap::splits(fx, s, p, b),
        Slot::Low => two::rise(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "boat" => boat_goes_round(fx, s, it, b),
        "river" => gap::river_lies(fx, s, it, b),
        _ => two::stand_by(fx, s, it, b),
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => pirouette(s, p, b, who),
        Slot::Low if who == p.who && b < 0.0 => two::looks_away(b),
        _ if who == p.who => sways(b),
        Slot::Lv2 => scooped(p, b, who),
        Slot::Lv3 => gap::over_the_crack(s, p, b, who),
        _ => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "boat" => in_the_boat(it, b, who),
        "river" => gap::on_the_river(s, it, b, who),
        "two" if who == it.by && b < it.goes => two::looks_away(b),
        _ => Body::SAME,
    }
}

/// It plays its slow tune and looks sad.
fn sways(b: f64) -> Body {
    let k = there(b, -3.4, 1.2, 0.6);
    Body {
        roll: 9.0 * k * wave(0.25 * b + 0.1),
        ..Body::SAME
    }
}

// ---- black water

/// Black water, and the moon on it.
const WATER: V3 = [13.0, 17.0, 34.0];
const DEEP: V3 = [30.0, 46.0, 92.0];
const SHEEN: V3 = [150.0, 186.0, 240.0];

/// `at` set `by` back from the camera, or nearer to it (less than 0), and the size that makes it look the same there: only what
/// it hides, and what hides it, changes.
fn set_back(s: &Scene, at: P3, by: f64) -> (P3, f64) {
    let (x, y, z) = s.geo.whole();
    let far = 1925.0 / z * std::f64::consts::FRAC_1_SQRT_2;
    let eye = (x, y + far, 17.5 + far);
    let k = 1.0 + by / dmath::hypot(dmath::hypot(at.0 - eye.0, at.1 - eye.1), at.2 - eye.2);
    (between(eye, at, k), k)
}

/// The edge of a pool, `r` in radius, that is never still.
fn shore(at: (f64, f64), r: f64, b: f64, seed: u32) -> impl Fn(f64) -> (f64, f64) {
    let (p, q) = (dice(seed, 1), dice(seed, 2));
    move |a: f64| {
        let turns = a / dmath::TAU;
        polar(
            at,
            a,
            r * (1.0 + 0.055 * wave(3.0 * turns + p + 0.16 * b) + 0.04 * wave(5.0 * turns + q - 0.11 * b)),
        )
    }
}

/// A pool of it on the boards round `at`, `r` in radius, with the moon on it and rings that go out: for whoever stands on it.
fn pool(fx: &mut Fx, at: (f64, f64), r: f64, b: f64, seed: u32) {
    if r < 3.0 {
        return;
    }
    let edge = shore(at, r, b, seed);
    let line = |k: f64, a0: f64, a1: f64, n: u32| -> Vec<(f64, f64)> {
        (0..=n)
            .map(|i| along(at, edge(lerp(a0, a1, f64::from(i) / f64::from(n))), k))
            .collect()
    };
    let round = |k: f64| line(k, 0.0, dmath::TAU, 30);
    {
        let mut pen = fx.floor();
        pen.poly(&round(1.07), SHEEN, 0.55);
        pen.poly(&round(1.0), WATER, 1.0);
        pen.poly(&round(0.8), mix(WATER, DEEP, 0.45), 0.6);
    }
    let mut pen = fx.light();
    for i in 0..2 {
        let u = (0.5 * b + 0.5 * f64::from(i)).rem_euclid(1.0);
        pen.ring(at, r * lerp(0.35, 0.95, u), 3.4, SHEEN, 0.5 * bump(u));
    }
    for (k, a0, a1, w) in [(0.86, 3.5, 4.6, 6.0), (0.66, 0.35, 1.15, 5.0)] {
        for l in line(k, a0, a1, 7).windows(2) {
            pen.line(l[0], l[1], w, SHEEN, 0.85);
        }
    }
}

/// Water for something to come out of or to sink in, round `at`, `r` in radius: this is all of it, under everybody; [`before`]
/// is the near half of it again, over what is in it.
fn water(fx: &mut Fx, s: &Scene, at: (f64, f64), r: f64, b: f64, seed: u32) {
    if r < 6.0 {
        return;
    }
    let edge = shore(at, r, b, seed);
    let on = |p: (f64, f64)| (p.0 - at.0, at.1 - p.1);
    let (back, k) = set_back(s, up(at, 0.5), 210.0);
    let mut t = Tool::sized(Place::level(back, 0.0), k);
    const N: u32 = 14;
    for (k, col) in [(1.08, SHEEN), (1.0, WATER)] {
        for i in 0..N {
            let a = |u: f64| on(along(at, edge((f64::from(i) + u) * dmath::TAU / f64::from(N)), k));
            t.slab(&[(0.0, 0.0), a(0.0), a(0.5), a(1.02)], col).flat();
        }
    }
    // the moon on it, behind whoever is in it
    t.oval((-0.08 * r, 0.56 * r), 0.5 * r, 0.2 * r, mix(WATER, DEEP, 0.9))
        .flat();
    rings(&mut t, r, b, (0.12, 0.88));
    let sickle: Vec<(f64, f64)> = (0..=5)
        .map(|i| on(along(at, edge(3.6 + 0.2 * f64::from(i)), 0.84)))
        .collect();
    t.taper(&sickle, 1.5, 4.0, SHEEN).flat();
    fx.tool(t);
}

/// The rings that go out over it, between the angles `from` (in half circles).
fn rings(t: &mut Tool, r: f64, b: f64, (from, to): (f64, f64)) {
    for i in 0..2 {
        let u = (0.5 * b + 0.5 * f64::from(i)).rem_euclid(1.0);
        let (far, w) = (r * lerp(0.4, 0.92, u), 2.4 * bump(u));
        if w < 0.5 {
            continue;
        }
        let pts: Vec<(f64, f64)> = (0..=8)
            .map(|i| polar((0.0, 0.0), dmath::PI * lerp(from, to, f64::from(i) / 8.0), far))
            .collect();
        t.taper(&pts, w, w, mix(DEEP, SHEEN, 0.35)).flat();
    }
}

/// The near half of [`water`], over something that is in it and `hides` to each side: whatever of that is under the water is hidden.
/// Where it comes out it is `wide` and `deep` to each side, with a line of foam round it.
fn before(fx: &mut Fx, s: &Scene, at: (f64, f64), r: f64, sides: (f64, f64, f64), b: f64, seed: u32) {
    before_by(fx, s, at, r, sides, (b, seed), 84.0);
}

/// The same `by` nearer to the camera than it is: no more than it takes, or it hides others who stand before it.
fn before_by(
    fx: &mut Fx,
    s: &Scene,
    at: (f64, f64),
    r: f64,
    (hides, wide, deep): (f64, f64, f64),
    (b, seed): (f64, u32),
    by: f64,
) {
    if r < 8.0 {
        return;
    }
    // (a little less than all of it: when the camera comes nearer it doesn't quite fit)
    let r = 0.9 * r;
    let (hides, wide) = (hides.min(0.97 * r), wide.min(0.8 * r));
    let edge = shore(at, r, b, seed);
    let (near, k) = set_back(s, up(at, 0.6), -by);
    let mut t = Tool::sized(Place::level(near, 0.0), k);
    const N: u32 = 12;
    let x = |i: u32| lerp(-hides, hides, f64::from(i) / f64::from(N));
    let half = |x: f64, w: f64, d: f64| {
        if x.abs() < w {
            d * (1.0 - (x / w) * (x / w)).sqrt()
        } else {
            0.0
        }
    };
    let shore = |x: f64| {
        let p = edge(dmath::atan2(half(x, r, r), x));
        (x, at.1 - p.1)
    };
    for i in 0..N {
        let (u, v) = (x(i), x(i + 1));
        t.slab(
            &[(u, -half(u, wide, deep)), (v, -half(v, wide, deep)), shore(v), shore(u)],
            WATER,
        )
        .flat();
    }
    rings(&mut t, r, b, (-0.74, -0.26));
    if wide > 6.0 {
        let foam: Vec<(f64, f64)> = (0..=8)
            .map(|i| lerp(-wide, wide, f64::from(i) / 8.0))
            .map(|x| (x, -half(x, wide, deep)))
            .collect();
        t.taper(&foam, 2.6, 2.6, SHEEN).flat();
    }
    fx.tool(t);
}

/// Water thrown up in a crown round `at`, `r` wide, `u` (0 to 1) of its way up and down again.
fn crown(fx: &mut Fx, at: (f64, f64), r: f64, high: f64, u: f64, col: V3, seed: u32) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    const N: u32 = 10;
    let far = r * lerp(0.75, 1.3, eo(u));
    for i in 0..N {
        let a = (f64::from(i) + 0.4 * dice(seed, i.into())) * dmath::TAU / f64::from(N);
        let h = high * (0.6 + 0.6 * dice(seed, 40 + u64::from(i))) * bump(0.12 + 0.88 * u);
        if h < 6.0 {
            continue;
        }
        let foot = polar(at, a, far);
        let tip = up(polar(at, a, far * 1.2), h);
        let l = dmath::hypot(dmath::hypot(tip.0 - foot.0, tip.1 - foot.1), tip.2);
        let mut t = Tool::new(Place::axis(up(foot, 0.0), (tip.0 - foot.0, tip.1 - foot.1, tip.2)));
        t.slab(
            &[(0.0, -7.0), (0.55 * l, -4.5), (l, 0.0), (0.55 * l, 4.5), (0.0, 7.0)],
            col,
        )
        .dot((l + 7.0 + 8.0 * u, 0.0), 4.2 * (1.0 - 0.5 * u), col);
        fx.tool(t);
    }
}

// ---- Still water

/// The point on the exact opposite side of the stage.
fn across(s: &Scene, p: (f64, f64)) -> (f64, f64) {
    let far = |n: u8| f64::from(n) - 1.0;
    let (a, z) = (s.geo.tc(0.0, 0.0), s.geo.tc(far(s.geo.cols), far(s.geo.rows)));
    (a.0 + z.0 - p.0, a.1 + z.1 - p.1)
}

/// Where the swan swims: over there, but never over somebody who stands there.
fn swims(s: &Scene, me: usize, t: f64) -> (f64, f64) {
    const ROOM: f64 = 88.0;
    let at = across(s, s.foot_at(me, t));
    let Some(v) = s.nearest(at, ROOM, |f| f == me) else {
        return at;
    };
    let foot = s.foot_at(v, t);
    let (d, way) = (dist(foot, at), angle(foot, at));
    let way = if d < 4.0 { dmath::PI / 2.0 } else { way };
    polar(foot, way, ROOM.max(d))
}

/// When the swan comes up, when she draws her head back, and when she is gone again.
const COMES_UP: (f64, f64) = (-3.5, -2.9);
const DRAWS_BACK: (f64, f64) = (-0.9, -0.25);
const DIVES: (f64, f64) = (0.65, 1.35);

/// The one she strikes turns on its toes like a dancer, twice, and stands crooked for a moment.
fn pirouette(_: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        return sways(b);
    }
    if Some(who) != p.foe() || b < 0.0 {
        return Body::SAME;
    }
    let on = there(b, 0.0, 1.7, 0.25);
    Body {
        turn: 900.0 * eo(seg(b, 0.0, 1.7)) * f64::from(u8::from(b < 1.7)),
        roll: 13.0 * on * wave(0.9 * b),
        squash: (1.0 - 0.16 * on, 1.0 + 0.2 * on),
        ..Body::up(16.0 * hop(b, 0.0, 0.8))
    }
}

fn still_water(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let age = b * s.beat;
    // its own water, that goes along with it
    let wet = |z: f64| eo(seg(b, COMES_UP.0 - 0.2, COMES_UP.1)) * (1.0 - ei(seg(b, z, z + 0.7)));
    pool(fx, s.foot(p.who), 74.0 * wet(0.9), b, 11);
    // and over there the swan, who goes the other way
    let at = swims(s, p.who, s.t);
    let round = 98.0 * wet(1.2);
    water(fx, s, at, round, b, 12);
    let foot = s.foot(foe);
    let was = swims(s, p.who, s.t - 0.12 * s.beat);
    let goes = if dist(was, at) > 1.5 {
        angle(was, at)
    } else {
        angle(at, foot)
    };
    // (between two steps she keeps her way, and at last she turns to whom she means)
    let begins = p.steps.last().map_or(-3.0, |l| l.0.1);
    let to = angle(at, foot);
    let swam = p.steps.last().map_or(to, |l| {
        let n = p.steps.len();
        let from = if n > 1 { p.steps[n - 2].1 } else { p.from };
        angle(across(s, s.at(from)), across(s, s.at(l.1)))
    });
    let way = if b < begins {
        if dist(was, at) > 1.5 { goes } else { swam }
    } else {
        turned(swam, to, eo(seg(b, begins, begins + 0.7)))
    };
    let deep = 112.0 * (1.0 - eo(seg(b, COMES_UP.0, COMES_UP.1))) + 118.0 * ei(seg(b, DIVES.0, DIVES.1));
    let hit = s.side(foe, at).0;
    let out = if b < DRAWS_BACK.1 {
        -bump(0.5 * seg(b, DRAWS_BACK.0, DRAWS_BACK.1))
    } else if b < 0.0 {
        lerp(-1.0, 1.0, ei(seg(b, DRAWS_BACK.1, 0.0)))
    } else {
        1.0 - eo(seg(b, 0.22, 0.75))
    };
    let glides = if dist(was, at) > 1.5 { 1.0 } else { 0.0 };
    let her = Swan {
        at,
        way,
        size: 1.0,
        deep: deep + 2.0 * wave(0.5 * b),
        out,
        to: hit,
        jaw: seg(b, DRAWS_BACK.0, DRAWS_BACK.1) * (1.0 - seg(b, 0.05, 0.3)),
        wings: 0.75 + 0.25 * seg(b, DRAWS_BACK.0, 0.0),
        look: s.mid(foe),
    };
    if deep < 0.95 * round {
        swan(fx, &her, b);
    }
    before(
        fx,
        s,
        at,
        round,
        (
            62.0,
            32.0 * (1.0 - seg(deep, 20.0, 70.0)),
            13.0 * (1.0 - seg(deep, 0.0, 60.0)),
        ),
        b,
        12,
    );
    // her wake: two white lines behind her
    if glides > 0.0 {
        for side in [-1.0, 1.0] {
            let a = polar(at, way + side * 2.5, 34.0);
            let z = polar(at, way + side * 2.65, 92.0);
            fx.trail(&[up(z, 2.0), up(a, 2.0)], 9.0, SWAN, 0.8);
        }
    }
    if let Some(u) = after(b, COMES_UP.0 + 0.1, 0.8) {
        crown(fx, at, 38.0, 46.0, u, SHEEN, 3);
    }
    // one white slash
    if b >= 0.0 {
        slash(fx, s, foe, angle(at, foot), b);
        fx.blow(hit, Some(angle(at, foot)), [200.0, 222.0, 255.0], 1.2, age, 5);
        for i in 0..4_u32 {
            if let Some(u) = after(b, 0.05 * f64::from(i), 1.7) {
                let (d, e) = (dice(8, i.into()), dice(9, i.into()));
                let at = polar(foot, dmath::TAU * (0.25 * f64::from(i) + 0.2 * d), 40.0 + 70.0 * eo(u));
                let h = 60.0 + 70.0 * bump(0.5 * eo(1.6 * u)) - 120.0 * u;
                feather(fx, up(at, h.max(4.0)), 0.7 * wave(0.8 * b + e) + e, 1.0 - ei(u));
            }
        }
    }
    fx.splash(up(at, 8.0), (b - DIVES.1 + 0.4) * s.beat, 0.6, 9, 240.0, SHEEN, 4);
}

/// A great white sickle right through the one who is hit.
fn slash(fx: &mut Fx, s: &Scene, foe: usize, way: f64, b: f64) {
    let Some(u) = after(b, 0.0, 0.55) else { return };
    let lean = if dmath::cos(way) < 0.0 { -1.0 } else { 1.0 };
    let (grown, left) = (eo(4.0 * u), ei(seg(u, 0.25, 1.0)));
    const N: usize = 12;
    let (near, k) = set_back(s, s.mid(foe), -70.0);
    let spot = |v: f64, k: f64| {
        let x = lerp(-88.0, 88.0, v);
        (lean * x, -0.75 * x + 22.0 * bump(v) - 16.0 + k * bump(v))
    };
    let mut t = Tool::sized(Place::facing(near, 0.0), k);
    for (k, col) in [(19.0, SHADE), (12.0, WHITE)] {
        for i in 0..N {
            let at = |j: usize| lerp(left, grown, j as f64 / N as f64);
            let (v, w) = (at(i), at(i + 1));
            t.slab(&[spot(v, k), spot(w, k), spot(w, -0.7 * k), spot(v, -0.7 * k)], col)
                .hot();
        }
    }
    fx.tool(t);
}

// ---- SWAN BOAT

/// How high whoever sits in it is over the water.
const SEAT: f64 = 17.0;
/// How far away the boat sets out, and from when until when it comes over.
const FAR_OFF: f64 = 250.0;
const COMES: (f64, f64) = (-3.0, -0.06);

/// Which way the boat goes as it comes for `foe` at the moment `t`: from where the English Horn is, but round everybody else.
fn comes_by(s: &Scene, me: usize, foe: usize, t: f64) -> f64 {
    let (foot, from) = (s.foot_at(foe, t), s.foot_at(me, t));
    let way = angle(from, foot);
    let (wide, deep) = ((s.geo.x0 + 30.0, s.geo.x1() - 30.0), (30.0, s.geo.depth() - 30.0));
    let cost = |i: usize| {
        let a = way + dmath::TAU * i as f64 / 16.0;
        let mut cost = dmath::sin(0.5 * (a - way)).abs() * 60.0;
        for k in 1..=5 {
            let at = polar(foot, a, -FAR_OFF * f64::from(k) / 5.0);
            let out = (wide.0 - at.0).max(at.0 - wide.1).max(deep.0 - at.1).max(at.1 - deep.1);
            cost += 1.5 * out.max(0.0);
            for v in (0..HEADS).filter(|&v| v != foe) {
                if let Some(((x, y, _), _)) = s.ball_at(v, t) {
                    cost += (95.0 - dist((x, y), at)).max(0.0);
                }
            }
        }
        cost
    };
    let best = (0..16).min_by(|&a, &b| cost(a).total_cmp(&cost(b))).unwrap_or(0);
    way + dmath::TAU * best as f64 / 16.0
}

/// The most fighters there can be.
const HEADS: usize = 8;

/// It is lifted out of the way of the boat, and sits in it on the big beat.
fn scooped(p: &Played, b: f64, who: usize) -> Body {
    if Some(who) != p.foe() || b >= 0.0 {
        return Body::SAME;
    }
    Body {
        roll: -14.0 * hop(b, -0.42, 0.0),
        ring: 1.0 - seg(b, -0.3, -0.1),
        ..Body::up(SEAT * seg(b, -0.4, 0.0) + 62.0 * hop(b, -0.42, 0.0))
    }
}

/// The boat with its water, wherever it is.
fn afloat(fx: &mut Fx, s: &Scene, n: Boat, wet: f64, b: f64, seed: u32) {
    let round = 104.0 * wet;
    water(fx, s, n.at, round, b, seed);
    // (no more of it than the water can hide)
    if n.size > 0.35 && n.deep < 0.8 * round {
        boat(fx, s, &n, b);
    }
    let sunk = 1.0 - seg(n.deep, 20.0, 90.0);
    before(fx, s, n.at, round, (72.0, 60.0 * sunk, 34.0 * sunk), b, seed);
}

/// White water behind it.
fn wake(fx: &mut Fx, at: (f64, f64), way: f64, k: f64, b: f64) {
    for i in 0..3_u32 {
        let u = (1.5 * b + f64::from(i) / 3.0).rem_euclid(1.0);
        for side in [-1.0, 1.0] {
            let from = polar(at, way + side * lerp(2.3, 2.75, u), 66.0 + 46.0 * u);
            fx.puff(up(from, 5.0), 17.0 * k, SWAN, 0.15 + 0.8 * u, 7 + u64::from(i));
        }
    }
}

/// It comes gliding over the squares, very slowly, with nobody in it.
fn boat_comes(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let age = b * s.beat;
    if b < 0.0 {
        let way = comes_by(s, p.who, foe, p.one);
        let u = seg(b, COMES.0, COMES.1);
        let foot = s.foot_at(foe, p.one);
        let at = polar(foot, way, -FAR_OFF * (1.0 - lerp(u, u * u * (3.0 - 2.0 * u), 0.7)));
        let rises = eo(seg(b, -3.65, -2.9));
        let n = Boat {
            at,
            way,
            size: lerp(0.45, 1.0, rises),
            deep: 80.0 * (1.0 - rises) + 2.5 * wave(0.5 * b),
            wheels: 1.4 * b,
            bow: 0.10 * hop(b, -0.5, 0.0),
            roll: 0.05 * wave(0.5 * b),
            look: s.mid(foe),
        };
        afloat(fx, s, n, eo(seg(b, -3.95, -3.35)), b, 21);
        if b > -2.8 {
            wake(fx, at, way, 1.0, b);
        }
        if let Some(u) = after(b, -3.5, 0.8) {
            crown(fx, at, 60.0, 46.0, u, SHEEN, 6);
        }
    }
    // splash!
    let foot = s.foot(foe);
    fx.blow(up(foot, 74.0), None, [176.0, 214.0, 255.0], 1.3, age, 9);
    if let Some(u) = after(b, 0.0, 0.9) {
        crown(fx, foot, 84.0, 84.0, u, SWAN, 7);
        crown(fx, foot, 68.0, 60.0, (1.3 * u).min(1.0), SHEEN, 8);
    }
    fx.splash(up(foot, 26.0), age, 0.8, 18, 430.0, SHEEN, 9);
    if let Some(u) = after(b, 0.0, 0.7) {
        fx.shock(foot, 170.0, u, SHEEN);
    }
}

/// When it reaches the corners of its little square after it has set out for the first, and the last one is home.
const CORNERS: [f64; 4] = [0.0, 1.0, 2.0, 3.0];

/// How the boat lies at beat `b`: which way, and how far its wheels have turned.
fn lies(s: &Scene, it: &Stay, on: usize, b: f64) -> (f64, f64) {
    let came = comes_by(s, it.by, on, it.from);
    // after a while it lies with its side to the viewer, its beak a little toward him
    let rest = if dmath::cos(came) < 0.0 { dmath::PI - 0.42 } else { 0.42 };
    let mut way = turned(came, rest, eo(seg(b, 0.3, 1.5)));
    let mut wheels = 0.35 * b;
    if let Some(t) = it.did.iter().find(|t| t.name == "pedals") {
        let since = b - t.b;
        wheels += 5.2 * (seg(since, -0.9, 3.0));
        for (i, l) in t.sq.windows(2).enumerate() {
            let to = angle(s.at(l[0]), s.at(l[1]));
            let begins = if i == 0 { -0.95 } else { CORNERS[i - 1] };
            way = turned(way, to, eo(seg(since, begins, begins + 0.32)));
        }
    } else if let Some(t) = it.did.iter().find(|t| t.name == "spins") {
        let u = seg(b - t.b, -0.8, 3.0);
        way += dmath::TAU * u;
        wheels += 4.0 * u;
    }
    (way, wheels)
}

/// Whoever sits in it bobs up and down, very serious, and climbs out as it sinks. Whoever is rammed tumbles away.
fn in_the_boat(it: &Stay, b: f64, who: usize) -> Body {
    if let Some(t) = it
        .all("rams")
        .find(|t| t.who.contains(&who) && b >= t.b && b < t.b + 0.7)
    {
        return Body {
            roll: 360.0 * eo(seg(b, t.b, t.b + 0.7)),
            ..Body::SAME
        };
    }
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    // (it goes down with its boat, up to its middle, and pops out of the water like a cork)
    let left = b - it.goes;
    let out = seg(left, POPS.0, POPS.1);
    let rows = it
        .did
        .iter()
        .find(|t| t.name == "pedals" || t.name == "spins")
        .map_or(0.0, |t| there(b, t.b - 0.9, t.b + 3.0, 0.2));
    let high = lerp(SEAT, -30.0, ei(seg(left, 0.1, POPS.0))) + 2.5 * wave(0.5 * b) + 3.0 * rows * wave(2.0 * b);
    Body {
        roll: (3.0 * wave(0.5 * b) + 7.0 * rows * wave(b)) * (1.0 - out)
            + 5.0 * spring(b) * (1.0 - seg(b, 0.0, 1.0))
            + 360.0 * eo(out) * f64::from(u8::from(out < 1.0)),
        squash: (1.0 + 0.16 * hop(b, 0.0, 0.3), 1.0 - 0.16 * hop(b, 0.0, 0.3)),
        ring: seg(out, 0.6, 1.0),
        ..Body::up(high * (1.0 - out) + 84.0 * bump(out) * f64::from(u8::from(out > 0.0)))
    }
}

/// When whoever sat in it pops out of the water, after the boat has begun to sink.
const POPS: (f64, f64) = (0.95, 1.5);

/// The boat under it: it waits, goes round one corner on every beat with its wheels whirling, and sinks, its beak last.
fn boat_goes_round(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    let left = b - it.goes;
    let foot = if left > 0.0 {
        s.foot_at(on, it.from + it.goes * s.beat)
    } else {
        s.foot(on)
    };
    let (way, wheels) = lies(s, it, on, b);
    let down = ei(seg(left, 0.1, 1.2));
    let rows = it
        .did
        .iter()
        .find(|t| t.name == "pedals")
        .map_or(0.0, |t| there(b, t.b - 0.85, t.b + 3.0, 0.15));
    let n = Boat {
        at: foot,
        way,
        size: 1.0 - 0.7 * seg(left, 0.7, 1.15),
        deep: 122.0 * down + 2.5 * wave(0.5 * b) - 6.0 * hop(b, 0.0, 0.4) - 3.0 * rows * wave(2.0 * b),
        wheels,
        bow: 0.55 * seg(left, 0.1, 0.8) + 0.05 * rows * wave(2.0 * b),
        roll: 0.05 * wave(0.5 * b) + 0.07 * rows * wave(b),
        look: moved(s.mid(on), (300.0 * dmath::cos(way), 300.0 * dmath::sin(way), 0.0)),
    };
    if left < 1.9 {
        afloat(
            fx,
            s,
            n,
            eo(seg(b, -0.5, 0.0)) * (1.0 - ei(seg(left, 1.05, 1.7))),
            b,
            21,
        );
    }
    if rows > 0.1 {
        wake(fx, foot, way, rows, b);
        for side in [-1.0, 1.0] {
            let at = moved(
                up(polar(foot, way + side * dmath::PI / 2.0, 64.0), 8.0),
                (0.0, 0.0, 0.0),
            );
            fx.splash(
                at,
                (b * 3.0).rem_euclid(1.0) * 0.3,
                0.3,
                4,
                190.0,
                SWAN,
                40 + (b * 3.0).floor().max(0.0) as u64,
            );
        }
    }
    for t in it.all("rams") {
        let (Some(&v), Some(&q)) = (t.who.first(), t.sq.first()) else {
            continue;
        };
        let age = (b - t.b) * s.beat;
        let at = s.at(q);
        fx.blow(
            up(at, 50.0),
            Some(angle(at, s.foot(v))),
            [255.0, 214.0, 90.0],
            1.0,
            age,
            31,
        );
        if let Some(u) = after(b, t.b, 0.7) {
            crown(fx, at, 70.0, 50.0, u, SWAN, 33);
        }
    }
    fx.splash(up(foot, 10.0), (left - POPS.0) * s.beat, 0.6, 12, 330.0, SHEEN, 35);
    // blub, blub
    for i in 0..5_u32 {
        if let Some(u) = after(left, 0.45 + 0.14 * f64::from(i), 0.4) {
            let at = polar(foot, 2.4 * f64::from(i), 9.0 * f64::from(i % 3));
            let mut t = Tool::new(Place::facing(up(at, 6.0 + 20.0 * u), 0.0));
            t.dot((0.0, 0.0), 4.0 + 7.0 * u, SHEEN).dot((-2.0, 3.0), 2.4, WHITE);
            fx.tool(t);
        }
    }
}
