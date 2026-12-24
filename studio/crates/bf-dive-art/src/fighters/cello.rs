//! Cello, William Tell: an apple on somebody's head and the arrow that always hits below it, a cactus to fall in love with, a bow
//! as long as the stage is wide, and at last the apple itself.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => hold_still(fx, s, p, b),
        Slot::Lv2 => heart_arrow(fx, s, p, b),
        Slot::Lv3 => take_a_bow(fx, s, p, b),
        Slot::Low => last_try(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "apple" => apple_on_a_head(fx, s, it, b),
        "cactus" => cactus_in_love(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => shot_below(s, p, b, who),
        Slot::Lv2 if who == p.who => leans_back(s, p, pull(b, &[-3.3], LOVE_FLIES.0)),
        Slot::Lv3 => ducking(s, p, b, who),
        Slot::Low => squashed(s, p, b, who),
        _ => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "apple" => wears_it(it, b, who),
        "cactus" => in_love(s, it, b, who),
        _ => Body::SAME,
    }
}

/// What its things are made of.
const HAIR: V3 = [252.0, 248.0, 236.0];
const STICK: V3 = [134.0, 62.0, 36.0];
const STEEL: V3 = [208.0, 216.0, 232.0];
const LEAF: V3 = [96.0, 196.0, 72.0];
const FLESH: V3 = [255.0, 246.0, 208.0];
const PIP: V3 = [112.0, 62.0, 34.0];
const SHADE: V3 = [172.0, 24.0, 44.0];
const PINK: V3 = [255.0, 92.0, 160.0];
const ROSE: V3 = [255.0, 190.0, 214.0];
const GREEN: V3 = [70.0, 178.0, 88.0];
const POT: V3 = [214.0, 108.0, 60.0];

/// Pressed down flat, `k` (0 to 1) of the way to a pancake.
fn pancake(k: f64) -> Body {
    Body {
        squash: (1.0 + 0.5 * k, 1.0 - 0.74 * k),
        ..Body::SAME
    }
}

/// `p` moved `far` along `way` (as long as it is).
fn on_by(p: P3, way: P3, far: f64) -> P3 {
    let long = (way.0 * way.0 + way.1 * way.1 + way.2 * way.2).sqrt().max(1e-6);
    let k = far / long;
    (p.0 + way.0 * k, p.1 + way.1 * k, p.2 + way.2 * k)
}

/// The way from one point to another.
fn way(p: P3, q: P3) -> P3 {
    (q.0 - p.0, q.1 - p.1, q.2 - p.2)
}

// ---- its bow and its arrows

/// How far it has bent its bow at beat `b`: a jerk further at every one of `jerks`, and the hair snaps back as it lets go at
/// `shot`.
fn pull(b: f64, jerks: &[f64], shot: f64) -> f64 {
    if b < shot {
        let one = 1.0 / jerks.len() as f64;
        return jerks.iter().map(|&j| one * eo(seg(b, j - 0.12, j + 0.26))).sum();
    }
    let u = b - shot;
    -0.3 * dmath::exp(-7.0 * u) * dmath::cos(26.0 * u)
}

/// It leans back as it bends its bow by `k`.
fn leans_back(s: &Scene, p: &Played, k: f64) -> Body {
    let foe = p.told("arrow").and_then(|t| t.who.first().copied());
    let to_right = foe.is_some_and(|f| s.foot(f).0 >= s.foot(p.who).0);
    Body {
        roll: if to_right { -13.0 } else { 13.0 } * k,
        ..Body::SAME
    }
}

/// How long an arrow is.
const LONG: f64 = 84.0;

/// The Cello's own bow, bent as an archer's, beside its ball toward `to`: `size` of its size, bent by `pulled` (0 to 1).
/// Where the hair is that an arrow lies on, and the way it points.
fn archers_bow(fx: &mut Fx, s: &Scene, who: usize, to: P3, size: f64, pulled: f64) -> (P3, P3) {
    let mid = s.mid(who);
    let dir = way(mid, to);
    let at = behind(on_by(mid, dir, MID + 4.0), -20.0);
    let place = Place::axis(at, dir);
    let (back, bend) = (10.0 + 34.0 * pulled, 16.0 + 12.0 * pulled);
    let tip = 62.0 - 11.0 * pulled;
    let mut t = Tool::sized(place, size);
    t.taper(&[(-4.0, tip), (-back, 0.0), (-4.0, -tip)], 3.4, 3.4, HAIR)
        .taper(
            &[
                (-6.0, tip),
                (0.62 * bend, 0.6 * tip),
                (bend, 0.0),
                (0.62 * bend, -0.6 * tip),
                (-6.0, -tip),
            ],
            6.4,
            6.4,
            STICK,
        )
        .slab(
            &[
                (-16.0, -tip + 9.0),
                (1.0, -tip + 9.0),
                (1.0, -tip - 6.0),
                (-16.0, -tip - 6.0),
            ],
            [44.0, 38.0, 52.0],
        )
        .dot((-7.0, -tip + 1.0), 3.6, WHITE)
        .dot((-5.0, tip), 6.6, STEEL)
        .metal();
    fx.tool(t);
    (place.point((-back * size, 0.0)), dir)
}

/// An arrow with its point at `tip`, flying toward `dir`, `size` of its size: with a point of steel, or a heart.
fn arrow(fx: &mut Fx, tip: P3, dir: P3, size: f64, heart: bool) {
    if size < 0.05 {
        return;
    }
    let feather = if heart { PINK } else { LEAF };
    let mut t = Tool::sized(Place::axis(tip, dir), size);
    t.rod((-LONG, 0.0), (-8.0, 0.0), 3.6, [236.0, 196.0, 128.0]);
    for up in [1.0, -1.0] {
        t.slab(
            &[
                (-LONG - 12.0, 13.0 * up),
                (-LONG + 14.0, 13.0 * up),
                (-LONG + 26.0, 1.5 * up),
                (-LONG, 1.5 * up),
            ],
            feather,
        );
    }
    if heart {
        t.slab(&[(-18.0, 15.0), (6.0, 0.0), (-18.0, -15.0), (-26.0, 0.0)], PINK)
            .dot((-22.0, 8.5), 9.5, PINK)
            .dot((-22.0, -8.5), 9.5, PINK);
    } else {
        t.slab(&[(-20.0, 12.0), (6.0, 0.0), (-20.0, -12.0), (-14.0, 0.0)], STEEL)
            .metal();
    }
    fx.tool(t);
}

/// A red apple with a leaf, `r` in radius, its middle at `at`.
fn apple(fx: &mut Fx, at: P3, r: f64, roll: f64) {
    if r < 2.0 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, roll), r / 20.0);
    t.taper(&[(0.0, 11.0), (1.0, 20.0), (4.0, 27.0)], 2.2, 2.6, PIP)
        .slab(
            &[
                (3.0, 19.0),
                (9.0, 28.0),
                (20.0, 31.0),
                (26.0, 27.0),
                (19.0, 19.0),
                (9.0, 16.0),
            ],
            LEAF,
        )
        // (this one is for its shadow on the boards)
        .dot((0.0, -2.0), 14.0, SHADE);
    for (x, y, r) in [
        (-6.5, 0.8, 15.5),
        (6.5, 0.8, 15.5),
        (-4.0, -5.0, 14.0),
        (4.0, -5.0, 14.0),
    ] {
        t.dot((x, y), r, SHADE).flat();
    }
    for (x, y, r) in [
        (-7.2, 2.0, 13.4),
        (5.2, 2.0, 13.4),
        (-4.4, -3.4, 12.4),
        (2.2, -3.4, 12.4),
    ] {
        t.dot((x, y), r, RED).flat();
    }
    t.oval((-9.0, 5.5), 7.6, 6.2, [246.0, 92.0, 84.0])
        .flat()
        .oval((-10.4, 7.6), 3.6, 3.2, [255.0, 226.0, 216.0])
        .flat();
    fx.tool(t);
}

/// A red sight that closes in on `at`: `r` in radius, turned by `turn`.
fn sight(fx: &mut Fx, at: P3, r: f64, turn: f64) {
    const EDGE: V3 = [255.0, 48.0, 60.0];
    let ring: Vec<(f64, f64)> = (0..=20)
        .map(|i| polar((0.0, 0.0), f64::from(i) * dmath::TAU / 20.0, r))
        .collect();
    let mut t = Tool::new(Place::facing(behind(at, -40.0), turn));
    t.taper(&ring, 3.2, 3.2, EDGE).flat();
    for i in 0..4 {
        let a = f64::from(i) * dmath::PI / 2.0;
        t.rod(polar((0.0, 0.0), a, r - 9.0), polar((0.0, 0.0), a, r + 12.0), 3.0, EDGE)
            .flat();
    }
    fx.tool(t);
}

// ---- Hold still

/// How big the apple is on somebody's head.
const APPLE: f64 = 27.0;
/// How long it flies from one head to another, in beats.
const THROWN: f64 = 0.65;
/// When it bends its bow, and when the arrow leaves.
const JERKS: [f64; 3] = [-3.0, -2.0, -1.0];
const SHOT: f64 = -0.42;

/// The middle of an apple on a ball with its top at `top`: over its bar, or that would hide it.
fn above(top: P3) -> P3 {
    moved(top, (0.0, 0.0, 0.8 * APPLE + 19.0))
}

/// The same on the head of `who`.
fn on_head(s: &Scene, who: usize) -> P3 {
    above(s.top(who))
}

fn hold_still(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.told("arrow").and_then(|t| t.who.first().copied()) else {
        return;
    };
    // the first time the Cello brings the apple itself
    if p.told("apple").is_some() && (-3.9..-3.0).contains(&b) {
        let fly = Throw::new(s.top(p.who), on_head(s, foe), 130.0).in_view(s, 30.0);
        let u = seg(b, -3.9, -3.0);
        apple(fx, fly.at(u), APPLE, dmath::TAU * u);
    }
    let on = s.beat * SHOT + p.one;
    let target = if b < SHOT {
        on_head(s, foe)
    } else {
        above(moved(s.mid_at(foe, on), (0.0, 0.0, MID)))
    };
    let size = spring(seg(b, -3.5, -3.1)) * (1.0 - ei(seg(b, 0.5, 0.8)));
    if size > 0.05 {
        let pulled = pull(b, &JERKS, SHOT);
        let (hair, dir) = archers_bow(fx, s, p.who, target, size, pulled);
        if b < SHOT {
            arrow(fx, on_by(hair, dir, LONG * size), dir, size, false);
            // it takes aim at the apple, truly
            let k = seg(b, -3.0, -2.7);
            if k > 0.0 {
                let from = on_by(hair, dir, LONG + 14.0);
                let to = on_by(target, dir, -34.0);
                let dots = (dist((from.0, from.1), (to.0, to.1)) / 44.0).floor().max(1.0);
                for i in 0..dots as u32 {
                    let u = (f64::from(i) + (1.5 * b).rem_euclid(1.0)) / dots;
                    let mut t = Tool::new(Place::facing(between(from, to, u), 0.0));
                    t.dot((0.0, 0.0), 5.2 * k, [255.0, 60.0, 66.0]).flat();
                    fx.tool(t);
                }
                let locks = pull(b, &JERKS, 9.0);
                sight(fx, target, 70.0 - 27.0 * locks, 0.9 * (1.0 - locks));
            }
        }
    }
    // over everybody straight at the apple, and at the last moment down below it
    let mid = s.mid_at(foe, p.one);
    let me = s.mid_at(p.who, on);
    let dir = way(me, target);
    let from = on_by(me, dir, MID + 40.0);
    let near = on_by(target, dir, -46.0);
    let (hits, ang) = {
        let way = angle((me.0, me.1), (mid.0, mid.1));
        (up(polar((mid.0, mid.1), way, -0.72 * MID), mid.2 + 16.0), way)
    };
    const DIPS: f64 = 0.8;
    let fly = Throw::new(from, near, 26.0);
    let spot = |u: f64| match u < DIPS {
        true => fly.at(u / DIPS),
        false => between(near, hits, (u - DIPS) / (1.0 - DIPS)),
    };
    if (SHOT..0.0).contains(&b) {
        let u = seg(b, SHOT, 0.0);
        let at = spot(u);
        let dir = way(spot((u - 0.03).max(0.0)), spot((u + 0.03).min(1.0)));
        let trail: Vec<P3> = (0..=8)
            .map(|i| spot((u - 0.4 + 0.05 * f64::from(i)).max(0.0)))
            .collect();
        fx.trail(&trail, 20.0, WHITE, 0.6);
        arrow(fx, on_by(at, dir, 12.0), dir, 1.0, false);
    }
    if b >= 0.0 && s.there(foe) {
        // there it sticks, and it trembles
        let down = way(near, hits);
        let long = (down.0 * down.0 + down.1 * down.1 + down.2 * down.2).sqrt();
        let shakes = 0.55 * dmath::exp(-2.6 * b) * wave(4.0 * b);
        let dir = (
            dmath::cos(ang) * 0.8 * long,
            dmath::sin(ang) * 0.8 * long,
            (-0.45 + shakes) * long,
        );
        let now = s.mid(foe);
        let at = moved(hits, way(mid, now));
        arrow(fx, on_by(at, dir, 16.0), dir, 1.0 - ei(seg(b, 2.3, 2.7)), false);
    }
    fx.blow(hits, Some(ang), RED, 1.15, b * s.beat, u64::from(p.sn));
    if let Some(u) = after(b, 0.0, 0.7) {
        fx.ring3(hits, 22.0 + 70.0 * eo(u), 9.0, WHITE, 1.0 - u);
    }
}

/// Whoever is shot jumps for pain.
fn shot_below(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        return leans_back(s, p, pull(b, &JERKS, SHOT));
    }
    if p.told("arrow").and_then(|t| t.who.first().copied()) != Some(who) {
        return Body::SAME;
    }
    let jump = hop(b, 0.08, 0.72);
    Body {
        by: (0.0, 0.0, 62.0 * jump + 16.0 * hop(b, 0.72, 0.98)),
        squash: (1.0 - 0.12 * jump, 1.0 + 0.2 * jump),
        ..Body::SAME
    }
}

/// Who has the apple at beat `b`, and what it does then: the last time it went from one to another.
fn last_way(it: &Stay, b: f64) -> Option<&Told> {
    let goes = |t: &&Told| matches!(t.name.as_str(), "thrown" | "rolls") && t.b <= b + 1e-6;
    it.did.iter().rfind(goes)
}

fn wearer(it: &Stay, b: f64) -> Option<usize> {
    match last_way(it, b) {
        Some(t) => t.who.get(1).copied(),
        None => it.came.who.first().copied(),
    }
}

/// How long the apple takes to roll over to the next one.
const ROLLED: f64 = 1.5;

fn apple_on_a_head(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if it.last("swells", b).is_some() {
        return;
    }
    let Some(who) = wearer(it, b) else { return };
    let gone = it.out(b, 0.9);
    let (mut at, mut roll) = (on_head(s, who), 0.0);
    if let Some(t) = last_way(it, b) {
        let (from, u) = (t.who[0], b - t.b);
        if t.name == "thrown" && u < THROWN {
            let u = u / THROWN;
            let lift = if from == who { 96.0 } else { 78.0 };
            at = Throw::new(on_head(s, from), at, lift).in_view(s, 34.0).at(u);
            roll = dmath::TAU * u;
        } else if t.name == "rolls" && u < ROLLED {
            // off the head of who is out, over the boards, and up on the next one
            let start = s.at(t.sq[0]);
            let end = along(start, (at.0, at.1), 1.0 - 60.0 / dist(start, (at.0, at.1)).max(61.0));
            let (falls, goes, hops) = (seg(u, 0.0, 0.35), seg(u, 0.25, 1.1), seg(u, 1.1, ROLLED));
            let floor = along(start, end, goes);
            let h = lerp(2.0 * MID + APPLE, APPLE, ei(falls)) + 26.0 * bump(seg(u, 0.35, 0.65));
            let ways = if end.0 >= start.0 { 1.0 } else { -1.0 };
            roll = ways * dist(start, end) * goes / APPLE;
            at = if hops > 0.0 {
                Throw::new(up(end, APPLE), at, 50.0).at(hops)
            } else {
                up(floor, h)
            };
        }
        let land = t.b + if t.name == "thrown" { THROWN } else { ROLLED };
        if let Some(u) = after(b, land, 0.55) {
            // plop
            fx.ring3(
                up((at.0, at.1), at.2 - 0.6 * APPLE),
                24.0 + 46.0 * eo(u),
                8.0,
                WHITE,
                1.0 - u,
            );
        }
    }
    let shaken = it
        .last("aimed", b)
        .map_or(0.0, |t| there(b, t.b + 0.15, t.b + 2.55, 0.3));
    at.0 += 3.4 * shaken * wave(6.0 * b);
    at.2 += 120.0 * bump(0.9 * gone) * f64::from(u8::from(gone > 0.0));
    apple(
        fx,
        at,
        APPLE * (1.0 - ei(gone)),
        roll + 0.12 * shaken * wave(5.0 * b) + 3.0 * gone,
    );
}

/// Whoever wears it trembles while the Cello takes aim, and whoever gets it knows what comes.
fn wears_it(it: &Stay, b: f64, who: usize) -> Body {
    let mut body = Body::SAME;
    let shakes = |k: f64| Body {
        by: (3.4 * k * wave(6.0 * b), 0.0, 0.0),
        ..Body::SAME
    };
    if wearer(it, b) == Some(who) {
        let aimed = it.last("aimed", b);
        body = body.and(shakes(aimed.map_or(0.0, |t| there(b, t.b + 0.15, t.b + 2.55, 0.3))));
    }
    for t in it.all("thrown") {
        if t.who.first() == Some(&who) {
            let k = hop(b, t.b - 0.4, t.b + 0.04) - 0.8 * hop(b, t.b, t.b + 0.4);
            body = body.and(Body {
                squash: (1.0 + 0.16 * k, 1.0 - 0.24 * k),
                ..Body::SAME
            });
        }
        if t.who.get(1) == Some(&who) {
            let land = t.b + THROWN;
            let k = hop(b, land - 0.02, land + 0.36);
            body = body.and(Body {
                squash: (1.0 + 0.2 * k, 1.0 - 0.3 * k),
                ..Body::SAME
            });
            body = body.and(shakes(there(b, land + 0.3, land + 1.3, 0.2)));
        }
    }
    body
}

// ---- LOVE HURTS

/// When the heart arrow leaves, and when it hits.
const LOVE_FLIES: (f64, f64) = (-2.55, -2.0);

/// A heart, `r` big, leaning by `roll`.
fn heart(fx: &mut Fx, at: P3, r: f64, roll: f64, col: V3) {
    if r < 2.5 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, roll), r / 10.0);
    t.dot((-5.0, 3.0), 5.8, col)
        .dot((5.0, 3.0), 5.8, col)
        .slab(&[(-10.2, 0.6), (0.0, 6.0), (10.2, 0.6), (0.0, -12.0)], col)
        .oval((-5.6, 5.0), 1.9, 1.6, WHITE)
        .flat();
    fx.tool(t);
}

/// `n` hearts that fly out of `at` every way, `r` far, `u` (0 to 1) of their way.
fn hearts(fx: &mut Fx, at: P3, r: f64, n: u32, u: f64, seed: u32) {
    for i in 0..n {
        let d = |k: u64| dice(seed, 10 * u64::from(i) + k);
        let ang = (f64::from(i) + 0.6 * d(0)) * dmath::TAU / f64::from(n);
        let page = Place::facing(at, 0.0);
        let far = r * eo(u) * (0.6 + 0.4 * d(1));
        let to = page.point(polar((0.0, 0.0), ang, far));
        let to = up((to.0, to.1), to.2 + 34.0 * u);
        heart(
            fx,
            to,
            (13.0 + 6.0 * d(2)) * (1.0 - ei(u)),
            0.5 * (d(3) - 0.5) + 0.5 * wave(u + d(4)),
            mix(PINK, RED, d(5)),
        );
    }
}

fn heart_arrow(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.told("arrow").and_then(|t| t.who.first().copied()) else {
        return;
    };
    let (t0, t1) = LOVE_FLIES;
    let time = |b: f64| p.one + b * s.beat;
    let to = s.mid_at(foe, time(t1).min(s.t.max(time(t0))));
    let size = spring(seg(b, -3.6, -3.2)) * (1.0 - ei(seg(b, -1.7, -1.4)));
    if size > 0.05 {
        let (hair, dir) = archers_bow(fx, s, p.who, to, size, pull(b, &[-3.0], t0));
        if b < t0 {
            arrow(fx, on_by(hair, dir, LONG * size), dir, size, true);
        }
    }
    let from = s.mid_at(p.who, time(t0));
    let ang = angle((from.0, from.1), (to.0, to.1));
    let hits = up(polar((to.0, to.1), ang, -0.6 * MID), to.2 + 14.0);
    if (t0..t1).contains(&b) {
        let fly = Throw::new(on_by(from, way(from, to), MID + 30.0), hits, 60.0);
        let u = seg(b, t0, t1);
        fx.trail(&fly.trail(u, 0.5), 26.0, PINK, 0.7);
        arrow(fx, fly.at(u), fly.way(u), 1.0, true);
        for i in 0..3 {
            let v = u - 0.16 * f64::from(i + 1);
            if v > 0.0 {
                heart(fx, moved(fly.at(v), (0.0, 0.0, 16.0 * wave(v * 2.0))), 11.0, 0.3, ROSE);
            }
        }
    }
    let age = (b - t1) * s.beat;
    fx.star(hits, 46.0, PINK, age, u64::from(p.sn));
    fx.flash(hits, PINK, 1.6, 110.0, age);
    if let Some(u) = after(b, t1, 1.0) {
        hearts(fx, s.mid(foe), 96.0, 8, u, p.sn);
    }
}

/// How close it holds the cactus: from its middle to that of the other one.
const HUGS: f64 = 58.0;
/// How long a hug lasts, in beats.
const TIGHT: f64 = 1.05;

/// How tight it hugs the cactus at beat `b`, 0 to 1.
fn hugged(it: &Stay, b: f64) -> f64 {
    let one = |t: &Told| ei(seg(b, t.b - 0.3, t.b)) * (1.0 - eo(seg(b, t.b + TIGHT, t.b + TIGHT + 0.3)));
    it.all("hug").map(one).fold(0.0, f64::max)
}

/// Whoever is in love is pink, runs with its head first, and hangs on the cactus.
fn in_love(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    let q = s.at(it.came.sq[0]);
    let hit = LOVE_FLIES.1 + 3.0;
    let dye = 0.5 * seg(b, hit, hit + 0.3) * (1.0 - seg(b, it.goes, it.goes + 0.8));
    let foot = s.foot(who);
    let k = hugged(it, b);
    let far = (dist(foot, q) - HUGS).max(0.0) * k;
    // it sways, floating on air, until it runs
    let floats = there(b, hit + 0.1, 2.0, 0.2);
    // (before it comes back for more it tears itself away, once)
    let torn = |t: &Told| 54.0 * there(b, t.b - 1.75, t.b, 0.4) * f64::from(u8::from(t.n == 1.0));
    let far = far - it.all("hug").map(torn).fold(0.0, f64::max) * (1.0 - k);
    let (x, y) = polar((0.0, 0.0), angle(foot, q), far);
    let mut body = Body {
        by: (x, y, 13.0 * floats * (1.0 + wave(b))),
        roll: 12.0 * floats * wave(0.5 * b) + 7.0 * k * wave(3.0 * b),
        squash: (1.0 - 0.14 * k, 1.0 + 0.08 * k),
        tint: dyed(s.color(who), PINK, dye),
        ..Body::SAME
    };
    for t in it.all("hug") {
        // ow
        let off = t.b + TIGHT;
        body = body.and(Body {
            by: (0.0, 0.0, 58.0 * hop(b, off, off + 0.55)),
            roll: 360.0 * (eo(seg(b, off, off + 0.6)) - seg(b, off + 0.6, off + 0.6001)),
            ..Body::SAME
        });
    }
    body
}

fn cactus_in_love(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let (Some(&sq), Some(&who)) = (it.came.sq.first(), it.came.who.first()) else {
        return;
    };
    let (q, out) = (s.at(sq), b - it.goes);
    let loved = s.there(who);
    let foot = s.foot(who);
    let to_right = foot.0 >= q.0;
    let k = hugged(it, b);
    fx.dust(q, 56.0, seg(b, 0.0, 0.8), u64::from(it.id));
    // up out of the boards, and at the end down again with a puff of petals
    let grown = spring(seg(b, 0.0, 0.6)) * (1.0 - ei(seg(out, 1.1, 1.5)));
    let lean = 0.06 * wave(0.5 * b) * (1.0 - k) + if to_right { 0.12 } else { -0.12 } * k;
    cactus(fx, q, grown, lean, seg(b, 0.45, 0.8), k);
    if k > 0.02 && loved {
        // its arms round the other one
        let (x, y, h) = s.mid(who);
        let ways = if to_right { 1.0 } else { -1.0 };
        for (up_by, long) in [(16.0, 34.0), (-12.0, 26.0)] {
            let near = (q.0, q.1.max(y) + 20.0, h + up_by - 6.0);
            let round = [
                (x - ways * 20.0, y + 0.95 * MID, h + up_by),
                (x + ways * long * k, y + 0.8 * MID, h + up_by + 3.0),
            ];
            fx.pipe(&[(near, 11.0), (round[0], 10.5), (round[1], 9.0)], GREEN, 0.0);
        }
    }
    for (i, t) in it.all("hug").enumerate() {
        let (age, last) = ((b - t.b) * s.beat, t.n == 1.0);
        let at = up(along(q, foot, 0.5), MID + 14.0);
        let seed = it.id * 13 + i as u32;
        fx.blow(at, None, PINK, if last { 0.9 } else { 1.25 }, age, u64::from(seed));
        fx.shock(foot, 130.0, seg(age, 0.0, 0.45), PINK);
        if let Some(u) = after(b, t.b, 1.2) {
            hearts(
                fx,
                at,
                if last { 90.0 } else { 130.0 },
                if last { 7 } else { 11 },
                u,
                seed,
            );
        }
        if loved && b >= t.b {
            spines(fx, s, who, b - t.b, seed);
        }
    }
    // one heart after the other bubbles up out of its head
    let hit = LOVE_FLIES.1 + 3.0;
    if loved && b > hit + 0.4 && out < 0.3 {
        let top = s.top(who);
        for i in 0..2 {
            let u = (0.75 * b + 0.5 * f64::from(i)).rem_euclid(1.0);
            let side = 20.0 * wave(0.9 * u + 0.5 * f64::from(i));
            heart(
                fx,
                (top.0 + side, top.1, top.2 + 22.0 + 58.0 * u),
                15.0 * bump(0.12 + 0.86 * u),
                0.2 * wave(u),
                mix(PINK, RED, 0.3),
            );
        }
    }
    cloud(fx, up(q, 40.0), 60.0, 10, ROSE, seg(out, 1.3, 2.0), it.id);
}

/// A fat green cactus in its pot on floor point `q`: `size` of its size, leaning by `lean`, its flower `open`, its arms wide
/// open but for `hugs`.
fn cactus(fx: &mut Fx, q: (f64, f64), size: f64, lean: f64, open: f64, hugs: f64) {
    if size < 0.05 {
        return;
    }
    const DARK: V3 = [40.0, 128.0, 64.0];
    const PALE: V3 = [150.0, 222.0, 128.0];
    let mut t = Tool::sized(Place::facing(up(q, 2.0), lean), 1.04 * size);
    // its arms
    if hugs < 0.5 {
        let wide = 1.0 - 0.7 * hugs;
        t.taper(
            &[(-18.0, 60.0), (-40.0 * wide, 60.0), (-48.0 * wide, 84.0)],
            11.5,
            10.5,
            GREEN,
        )
        .taper(
            &[(18.0, 70.0), (40.0 * wide, 70.0), (48.0 * wide, 96.0)],
            11.5,
            10.5,
            GREEN,
        );
    }
    t.taper(&[(0.0, 32.0), (0.0, 58.0), (0.0, 100.0)], 25.0, 23.0, GREEN);
    for x in [-13.0, 0.0, 13.0] {
        t.rod((x, 36.0), (0.8 * x, 62.0), 1.7, DARK).flat();
    }
    // spines all over
    for (x, y, a) in [
        (-24.0, 48.0, 2.8),
        (24.0, 46.0, 0.3),
        (-22.0, 108.0, 2.4),
        (22.0, 110.0, 0.7),
        (-9.0, 121.0, 1.9),
        (10.0, 121.0, 1.2),
        (-24.0, 78.0, 3.1),
        (24.0, 90.0, 0.1),
    ] {
        t.taper(&[(x, y), polar((x, y), a, 11.0)], 2.2, 0.8, HAIR);
    }
    // two eyes that ask for a hug, and red cheeks
    for x in [-9.5, 9.5] {
        t.dot((x, 88.0), 6.0, [30.0, 34.0, 48.0])
            .dot((x - 1.6, 90.4), 2.4, WHITE)
            .flat()
            .oval((1.75 * x, 78.0), 4.6, 3.2, [255.0, 140.0, 150.0])
            .flat();
    }
    t.taper(&[(-5.0, 78.0), (0.0, 74.5), (5.0, 78.0)], 1.7, 1.7, [30.0, 34.0, 48.0])
        .flat();
    // its pot
    t.slab(&[(-20.0, 0.0), (-26.0, 30.0), (26.0, 30.0), (20.0, 0.0)], POT)
        .slab(
            &[(-30.0, 28.0), (-30.0, 41.0), (30.0, 41.0), (30.0, 28.0)],
            mix(POT, WHITE, 0.16),
        )
        .rod((-22.0, 14.0), (22.0, 14.0), 2.2, PALE);
    // its flower
    if open > 0.05 {
        let c = (0.0, 129.0);
        for i in 0..5 {
            let a = dmath::PI / 2.0 + f64::from(i) * dmath::TAU / 5.0;
            t.dot(polar(c, a, 10.0 * open), 8.6 * open, PINK);
        }
        t.dot(c, 7.0 * open, GOLD);
    }
    fx.tool(t);
}

/// Long spines stick out all over the ball of `who`, `b` beats after the hug, and pop out one after the other.
fn spines(fx: &mut Fx, s: &Scene, who: usize, b: f64, seed: u32) {
    const N: u32 = 12;
    /// They come through when the hug has been seen.
    const COME: f64 = 0.4;
    let mid = s.mid(who);
    let mut t = Tool::new(Place::facing(behind(mid, -34.0), 0.0));
    let mut any = false;
    for i in 0..N {
        let d = |k: u64| dice(seed, 60 + 7 * u64::from(i) + k);
        let ang = (f64::from(i) + 0.4 * d(0)) * dmath::TAU / f64::from(N);
        let off = 1.9 + 0.1 * f64::from(i * 5 % N);
        let come = COME + 0.025 * f64::from(i * 7 % N);
        let k = 1.25 * spring(seg(b, come, come + 0.25));
        if b < come {
            continue;
        } else if b < off {
            let (near, far) = (MID * (0.6 + 0.3 * d(1)), MID + 16.0 + 8.0 * d(2));
            t.taper(
                &[polar((0.0, 0.0), ang, near), polar((0.0, 0.0), ang, lerp(near, far, k))],
                5.4,
                1.6,
                [255.0, 244.0, 178.0],
            );
            any = true;
        } else if let Some(u) = after(b, off, 0.35) {
            let at = Place::facing(mid, 0.0).point(polar((0.0, 0.0), ang, MID + 26.0 + 60.0 * u));
            let mut one = Tool::new(Place::facing(at, 7.0 * u + ang));
            one.rod((-12.0, 0.0), (12.0, 0.0), 2.6 * (1.0 - u), [255.0, 244.0, 178.0]);
            fx.tool(one);
        }
    }
    if any {
        fx.tool(t);
    }
}

// ---- TAKE A BOW

/// When it sweeps over them for the first time, and when it comes back: on the big beat it is on them.
const FIRST: (f64, f64) = (-3.6, -1.25);
const BACK: f64 = -0.24;

/// How far it goes past the stage's edges.
const PAST: (f64, f64) = (70.0, 95.0);

/// The line over the stage that the big bow is on at beat `b`, and how high: from the wall to the crowd, and back. None once
/// it is gone.
fn bow_at(s: &Scene, p: &Played, b: f64) -> Option<(f64, f64)> {
    let (back, front) = (s.geo.y0 - PAST.0, s.geo.front() + PAST.1);
    if b < FIRST.1 {
        return Some((lerp(back, front, seg(b, FIRST.0, FIRST.1)), 40.0));
    }
    // it turns round in front of the stage, draws back, and here it comes
    let waits = seg(b, FIRST.1, BACK);
    if b < BACK {
        return Some((front + 34.0 * bump(waits), 40.0 + 26.0 * bump(waits)));
    }
    let foes = p.told("mows").map_or(&[][..], |t| &t.who);
    let sum: f64 = foes.iter().map(|&v| s.foot_at(v, p.one - 0.02).1).sum();
    let on = sum / foes.len().max(1) as f64 + 44.0;
    let y = front + (on - front) * (b - BACK) / -BACK;
    (y > back).then_some((y, 46.0))
}

/// When it passes over floor line `y` for the first time.
fn passes(s: &Scene, y: f64) -> f64 {
    let (back, front) = (s.geo.y0 - PAST.0, s.geo.front() + PAST.1);
    lerp(FIRST.0, FIRST.1, (y - back) / (front - back))
}

/// They go down flat as it comes, pop up again, are very proud, and then it comes back. Its own side skips over it.
fn ducking(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let foe = p.told("ducks").is_some_and(|t| t.who.contains(&who));
    let pass = passes(s, s.foot(who).1);
    if !foe {
        if s.ring(who) != s.ring(p.who) {
            return Body::SAME;
        }
        // (and the Cello takes a bow)
        let bows = if who == p.who {
            hop(b, 0.75, 1.45) + hop(b, 1.55, 2.25)
        } else {
            0.0
        };
        let jump = hop(b, pass - 0.3, pass + 0.3) + 1.15 * hop(b, -0.3, 0.34);
        return Body {
            by: (0.0, 0.0, 88.0 * jump),
            roll: 38.0 * bows,
            squash: (1.0 + 0.08 * bows, 1.0 - 0.12 * bows),
            ..Body::SAME
        };
    }
    let down = eo(seg(b, pass - 0.32, pass - 0.12)) * (1.0 - seg(b, pass + 0.2, pass + 0.24));
    let pops = seg(b, pass + 0.2, pass + 0.7);
    let popped = if pops > 0.0 { 1.0 - spring(pops) } else { 0.0 };
    let duck = pancake(down + popped);
    // puffed up with pride, looking left and right
    let proud = seg(b, pass + 0.45, pass + 0.8) * (1.0 - seg(b, -0.03, 0.0));
    let pride = Body {
        by: (0.0, 0.0, 15.0 * proud * wave(b + 0.25).abs()),
        scale: 1.0 + 0.17 * proud,
        turn: 52.0 * proud * wave(0.5 * (b - pass)),
        ..Body::SAME
    };
    // mown down: head over heels, and flat on the floor
    let gone = eo(seg(b, 0.0, 0.85));
    let flat = seg(b, 0.55, 0.85) * (1.0 - eo(seg(b, 1.5, 1.9)));
    let mown = Body {
        by: (0.0, -30.0 * bump(gone), 96.0 * hop(b, 0.0, 0.85)),
        roll: -720.0 * (gone - seg(b, 0.85, 0.8501)),
        ..Body::SAME
    };
    duck.and(pride).and(mown).and(pancake(0.8 * flat))
}

fn take_a_bow(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let age = b * s.beat;
    let (x0, x1) = (s.geo.x0, s.geo.x1());
    let (mid, half) = (0.5 * (x0 + x1), 0.5 * (x1 - x0) + 46.0);
    if let Some((y, h)) = bow_at(s, p, b).filter(|_| b > FIRST.0) {
        // drawn along a little, as on a string
        let drawn = 16.0 * wave(0.5 * b);
        let tilt = 0.05 * hop(b, FIRST.1, BACK);
        big_bow(fx, (mid + drawn, y, h), half, tilt);
        // the wind of it on the boards
        let (behind, k) = if b < FIRST.1 { (-1.0, 0.24) } else { (1.0, 0.75) };
        if b < FIRST.1 || b > BACK {
            for i in 0..5 {
                let y = y + behind * (22.0 + 26.0 * f64::from(i));
                let a = k * (1.0 - 0.18 * f64::from(i));
                let mut pen = fx.light();
                pen.line((x0 + 8.0, y), (x1 - 8.0, y), 26.0, [226.0, 214.0, 255.0], 0.45 * a);
            }
        }
    }
    // how proud they are: gold rays round everyone who has got up again
    let foes: Vec<usize> = p.told("ducks").map_or(Vec::new(), |t| t.who.clone());
    for (n, &foe) in foes.iter().enumerate() {
        let pass = passes(s, s.foot(foe).1);
        let k = seg(b, pass + 0.55, pass + 0.8) * (1.0 - seg(b, -0.2, -0.05));
        if k > 0.0 && s.there(foe) {
            let (x, y, h) = s.mid(foe);
            for i in 0..8 {
                let a = f64::from(i) * dmath::TAU / 8.0 + 0.35 * b;
                let page = Place::facing(behind((x, y, h), 30.0), 0.0);
                let r = 62.0 + 7.0 * wave(b + 0.5 * f64::from(i % 2));
                let mut ray = Tool::new(page);
                ray.slab(
                    &[
                        polar((0.0, 0.0), a - 0.10, r),
                        polar((0.0, 0.0), a, r + 25.0 * k),
                        polar((0.0, 0.0), a + 0.10, r),
                    ],
                    GOLD,
                )
                .flat();
                fx.tool(ray);
            }
        }
        if b < 0.0 {
            // the wind over a flat one
            if let Some(u) = after(b, pass - 0.1, 0.6) {
                fx.dust(s.foot(foe), 66.0, u, u64::from(p.sn) + n as u64);
            }
            continue;
        }
        let foot = s.foot_at(foe, p.one);
        let at = up((foot.0 + 26.0, foot.1 + 20.0), MID + 8.0);
        let seed = u64::from(p.sn) * 7 + n as u64;
        fx.blow(at, Some(-dmath::PI / 2.0), [206.0, 150.0, 255.0], 1.25, age, seed);
        fx.chips(at, Some(-dmath::PI / 2.0), age, 0.9, 9, 380.0, STICK, seed);
        dizzy(
            fx,
            up(s.foot(foe), 58.0),
            0.6 * b,
            there(b, 0.8, 2.4, 0.25),
            [255.0, 246.0, 200.0],
        );
        fx.dust(foot, 70.0, seg(b, 0.8, 1.5), seed);
    }
}

/// A cello's bow across the whole stage, its middle at `at`: `half` of its length to either side, tipped by `tilt`.
fn big_bow(fx: &mut Fx, at: P3, half: f64, tilt: f64) {
    const N: i32 = 12;
    let place = Place::facing(at, tilt);
    let mut t = Tool::new(place);
    // the hair, a wide white band
    t.slab(
        &[
            (-half + 30.0, -20.0),
            (-half + 30.0, -4.0),
            (half - 12.0, -4.0),
            (half - 12.0, -20.0),
        ],
        HAIR,
    )
    .rod((-half + 34.0, -12.0), (half - 14.0, -12.0), 1.6, [214.0, 206.0, 196.0])
    .flat();
    // the stick, bent toward it in its middle
    let bent: Vec<(f64, f64)> = (0..=N)
        .map(|i| {
            let u = f64::from(i) / f64::from(N);
            (lerp(-half - 18.0, half, u), 27.0 - 13.0 * bump(u))
        })
        .collect();
    t.taper(&bent, 11.0, 8.0, STICK);
    let shine: Vec<(f64, f64)> = bent[1..bent.len() - 1].iter().map(|&(x, y)| (x, y + 4.5)).collect();
    t.taper(&shine, 2.6, 2.2, [226.0, 142.0, 92.0]).flat();
    // the frog with its pearl eye and its screw, and the silver tip
    t.slab(
        &[
            (-half - 12.0, 20.0),
            (-half - 8.0, -24.0),
            (-half + 44.0, -24.0),
            (-half + 52.0, 20.0),
        ],
        [48.0, 40.0, 58.0],
    )
    .dot((-half + 18.0, 0.0), 9.5, [236.0, 240.0, 250.0])
    .rod((-half - 30.0, 27.0), (-half - 16.0, 27.0), 9.5, STEEL)
    .metal()
    .slab(
        &[
            (half - 16.0, 34.0),
            (half + 12.0, 30.0),
            (half + 2.0, -24.0),
            (half - 14.0, -24.0),
        ],
        STEEL,
    )
    .metal();
    fx.tool(t);
}

// ---- LAST TRY, HONEST

/// How big the apple is after every jump, and how flat whoever is under it.
const SWELLS: [(f64, f64); 4] = [(APPLE, 0.0), (48.0, 0.35), (76.0, 0.7), (104.0, 1.0)];
/// How long a half takes for a square, in beats, and when it sets off: as in the rules.
const HALF_ROLLS: f64 = 0.25;
const HALF_GOES: f64 = 0.125;

/// How big the apple is at beat `b`, and how flat the one under it.
fn swollen(b: f64) -> (f64, f64) {
    let mut now = SWELLS[0];
    for (i, jump) in JERKS.into_iter().enumerate() {
        let u = seg(b, jump - 0.04, jump + 0.5);
        if u > 0.0 {
            let k = spring(u);
            now = (
                lerp(SWELLS[i].0, SWELLS[i + 1].0, k),
                lerp(SWELLS[i].1, SWELLS[i + 1].1, k.min(1.0)),
            );
        }
    }
    now
}

fn squashed(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        return leans_back(s, p, pull(b, &JERKS, SHOT));
    }
    let foe = p.told("apple").and_then(|t| t.who.first().copied());
    if foe == Some(who) {
        // flatter with every jump, a stain for a while, and up again
        let up_again = spring(seg(b, 1.3, 1.9));
        let k = if b < 0.0 { swollen(b).1 } else { 1.0 - up_again };
        return pancake(1.08 * k).and(Body::up(40.0 * hop(b, 1.35, 1.85)));
    }
    let over = p.all("over").find(|t| t.who.first() == Some(&who));
    over.map_or(Body::SAME, |t| {
        let k = eo(seg(b, t.b - 0.12, t.b)) * (1.0 - seg(b, t.b + 0.6, t.b + 0.61));
        let back = seg(b, t.b + 0.6, t.b + 1.1);
        let back = if back > 0.0 { 1.0 - spring(back) } else { 0.0 };
        pancake(k + back)
    })
}

fn last_try(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(told) = p.told("apple") else { return };
    let (Some(&foe), Some(&was)) = (told.who.first(), told.who.get(1)) else {
        return;
    };
    let (foot, age) = (s.foot(foe), b * s.beat);
    let (r, flat) = swollen(b);
    // on what is left of the one under it
    let low = 2.0 * MID * (1.0 - 0.8 * flat);
    let middle = up((foot.0, foot.1 + 30.0 * flat), low + 0.86 * r - 8.0 * flat);
    if b < -3.05 {
        // it comes from whoever wore it, or from the Cello
        let from = if told.n == 0.0 { s.top(p.who) } else { on_head(s, was) };
        let u = seg(b, -3.7, -3.1);
        if told.n == 0.0 || was != foe {
            if u > 0.0 {
                let fly = Throw::new(from, on_head(s, foe), 110.0).in_view(s, 30.0);
                apple(fx, fly.at(u), APPLE, dmath::TAU * u);
            }
        } else if b >= told.b {
            apple(fx, on_head(s, foe), APPLE, 0.0);
        }
    } else if b < 0.0 {
        // three jumps, and silence
        let near = 1.0 - (b.rem_euclid(1.0));
        let throb = 1.0 + 0.012 * wave(4.0 * b) * near;
        apple(
            fx,
            middle,
            r * throb,
            0.05 * wave(3.0 * b) * near * f64::from(u8::from(b < -0.6)),
        );
        for (i, jump) in JERKS.into_iter().enumerate() {
            let age = (b - jump) * s.beat;
            fx.shock(foot, 80.0 + 60.0 * i as f64, seg(age, 0.0, 0.4), RED);
            fx.dust(
                foot,
                50.0 + 38.0 * i as f64,
                seg(b, jump, jump + 0.7),
                u64::from(p.sn) + i as u64,
            );
        }
    }
    // the arrow
    let on = p.one + SHOT * s.beat;
    let size = spring(seg(b, -3.5, -3.1)) * (1.0 - ei(seg(b, 0.6, 0.9)));
    let target = if b < SHOT {
        middle
    } else {
        up((foot.0, foot.1 + 30.0), 110.0)
    };
    if size > 0.05 {
        let (hair, dir) = archers_bow(fx, s, p.who, target, size, pull(b, &JERKS, SHOT));
        if b < SHOT {
            arrow(fx, on_by(hair, dir, LONG * size), dir, size, false);
        }
    }
    if (SHOT..0.0).contains(&b) {
        let me = s.mid_at(p.who, on);
        let dir = way(me, target);
        let fly = Throw::new(on_by(me, dir, MID + 40.0), on_by(target, dir, -40.0), 20.0);
        let u = seg(b, SHOT, 0.0);
        fx.trail(&fly.trail(u, 0.5), 24.0, WHITE, 0.7);
        arrow(fx, on_by(fly.at(u), fly.way(u), 16.0), fly.way(u), 1.15, false);
    }
    if b < 0.0 {
        return;
    }
    let Some(split) = p.told("splits") else { return };
    let here = s.foot_at(foe, p.one);
    let at = up((here.0, here.1 + 40.0), 110.0);
    // crack: juice and pips
    fx.blow(at, None, [255.0, 232.0, 120.0], 1.9, age, u64::from(p.sn));
    fx.splash(at, age, 0.9, 12, 520.0, FLESH, u64::from(p.sn));
    fx.chips(at, None, age, 0.9, 7, 420.0, PIP, u64::from(p.sn));
    fx.shock(here, 230.0, seg(age, 0.0, 0.5), RED);
    // a puddle round who was under it
    let wet = eo(seg(b, 0.0, 0.4)) * (1.0 - seg(b, 2.0, 2.8));
    for (dx, dy, r) in [
        (0.0, 6.0, 62.0),
        (-52.0, 16.0, 24.0),
        (50.0, -8.0, 28.0),
        (20.0, 34.0, 26.0),
    ] {
        fx.floor().disc(
            (here.0 + dx * wet, here.1 + dy),
            r * wet,
            [244.0, 214.0, 110.0],
            0.85 * wet,
        );
    }
    // the halves roll off both ways like wheels
    let left = split.n as usize;
    let ends = [
        split.sq.get(left.wrapping_sub(1)).filter(|_| left > 0),
        split.sq.last().filter(|_| split.sq.len() > left),
    ];
    const R: f64 = 98.0;
    for (ways, end) in [-1.0, 1.0].into_iter().zip(ends) {
        let far = 100.0 * ((b - HALF_GOES) / HALF_ROLLS).max(0.0);
        let opens = 34.0 * eo(seg(b, 0.0, HALF_GOES));
        let x = here.0 + ways * (far + opens);
        let last = end.map_or(here.0, |&q| s.at(q).0);
        // over the edge it goes down, and is gone
        let past = (ways * (x - last) - 70.0).max(0.0);
        let shrinks = seg(past, 240.0, 420.0);
        if shrinks >= 1.0 {
            continue;
        }
        // up over everybody on its way
        let bumps: f64 = p
            .all("over")
            .filter_map(|t| t.who.first())
            .map(|&v| 26.0 * bump(0.5 + (s.foot(v).0 - x) / 150.0))
            .sum();
        let h = R + bumps - 0.006 * past * past;
        let roll = ways * (far + opens) / R;
        half_apple(fx, (x, here.1 + 34.0, h), R * (1.0 - shrinks), roll, ways);
        if past <= 0.0 && far > 0.0 {
            for i in 0..3u32 {
                let u = (3.0 * b + f64::from(i) / 3.0).rem_euclid(1.0);
                let foot = (x - ways * (20.0 + 70.0 * u), here.1 + 30.0);
                if fx.over_boards(foot) {
                    fx.puff(up(foot, 10.0 + 10.0 * u), 24.0, FLESH, u, u64::from(p.sn * 3 + i));
                }
            }
        }
    }
    for (i, t) in p.all("over").enumerate() {
        let Some(&v) = t.who.first() else { continue };
        let (foot, age) = (s.foot_at(v, p.one + t.b * s.beat), (b - t.b) * s.beat);
        fx.blow(
            up((foot.0, foot.1 + 34.0), 26.0),
            None,
            RED,
            1.0,
            age,
            u64::from(p.sn) * 5 + i as u64,
        );
        fx.splash(
            up(foot, 20.0),
            age,
            0.6,
            8,
            330.0,
            FLESH,
            u64::from(p.sn) + 31 + i as u64,
        );
    }
}

/// Half an apple on its edge, its white side to the camera: `r` in radius, its middle at `at`, rolled on by `roll`; `ways` says
/// which half.
fn half_apple(fx: &mut Fx, at: P3, r: f64, roll: f64, ways: f64) {
    let mut t = Tool::sized(Place::facing(at, roll), r / 100.0);
    // the stem and its leaf show how it turns
    t.taper(&[(0.0, 70.0), (4.0, 98.0), (14.0, 122.0)], 7.0, 8.0, PIP);
    if ways > 0.0 {
        t.slab(
            &[(12.0, 96.0), (40.0, 128.0), (84.0, 132.0), (98.0, 114.0), (64.0, 92.0)],
            LEAF,
        );
    }
    t.dot((-28.0, 6.0), 74.0, RED)
        .dot((28.0, 6.0), 74.0, RED)
        .dot((-16.0, -28.0), 72.0, RED)
        .dot((16.0, -28.0), 72.0, RED)
        .dot((-24.0, 4.0), 62.0, FLESH)
        .flat()
        .dot((24.0, 4.0), 62.0, FLESH)
        .flat()
        .dot((0.0, -26.0), 66.0, FLESH)
        .flat()
        .oval((0.0, -8.0), 30.0, 40.0, [238.0, 222.0, 150.0])
        .flat();
    for (x, y, a) in [
        (-13.0, 6.0, 1.9),
        (13.0, 6.0, 1.25),
        (-12.0, -26.0, 4.4),
        (12.0, -26.0, 5.0),
    ] {
        t.taper(&[(x, y), polar((x, y), a, 15.0)], 7.6, 3.0, PIP);
    }
    fx.tool(t);
}
