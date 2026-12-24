//! Marimba, the piñata party: a mallet that whacks sweets out of you, a dotted cloth over your eyes, a tiny grandmother with a
//! slipper, and a conga line in party hats.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => no_peeking(fx, s, p, b),
        Slot::Lv2 => your_turn(fx, s, p, b),
        Slot::Lv3 => grandmas_turn(fx, s, p, b),
        Slot::Low => conga_line(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "sweet" => sweet_on_the_floor(fx, s, it, b),
        "blindfold" => blindfolded(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => at_the_party(s, p, b, who),
        Slot::Lv2 if who == p.who => twirls(b),
        Slot::Lv3 => by_the_ear(s, p, b, who),
        Slot::Low => in_the_line(p, b, who),
        _ => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "sweet" => gulps(s, it, b, who),
        "blindfold" => in_the_dark(s, it, b, who),
        _ => Body::SAME,
    }
}

/// The colours of its party.
const PINK: V3 = [255.0, 84.0, 158.0];
const SUN: V3 = [255.0, 212.0, 58.0];
const TEAL: V3 = [32.0, 214.0, 204.0];
const LIME: V3 = [150.0, 228.0, 66.0];
const SKY: V3 = [86.0, 150.0, 255.0];
const PARTY: [V3; 5] = [PINK, SUN, TEAL, LIME, SKY];
/// Its blindfold, and what else there is.
const CLOTH: V3 = [226.0, 38.0, 52.0];
const ROPE: V3 = [214.0, 170.0, 106.0];
const PAPER: V3 = [252.0, 246.0, 236.0];
const HEALTHY: V3 = [84.0, 230.0, 96.0];

/// The point `up` from the middle of the ball at `mid` where its head would be, seen from the front; it leans by `lean`.
fn crown(mid: P3, lean: f64, up: f64) -> P3 {
    Place::facing(mid, lean).point((0.0, up))
}

/// Its party paper in the air: all the colours, thrown from `at` `age` seconds ago.
fn confetti(fx: &mut Fx, at: P3, age: f64, n: u64, speed: f64, seed: u64) {
    for (i, col) in PARTY.into_iter().enumerate() {
        fx.chips(at, None, age, 1.15, n, speed, col, seed * 5 + i as u64);
    }
}

// ---- the cloth

/// The dotted cloth tied round the ball with its middle at `mid`, which leans by `roll` degrees: its knot `turned` round
/// it (whole turns, 0 in front), `k` (0 to 1) of it there, its ends flying by `b`.
fn tied(fx: &mut Fx, mid: P3, roll: f64, turned: f64, k: f64, b: f64) {
    if k < 0.05 {
        return;
    }
    let lean = roll.to_radians();
    let edge = |u: f64, high: f64, sag: f64| {
        let wide = (43.5 * 43.5 - high * high).sqrt();
        (u * wide, high - sag * (1.0 - u * u))
    };
    let (over, under) = (|u: f64| edge(u, 28.0, 11.0), |u: f64| edge(u, 1.0, 13.0));
    // the ends at its knot, before the ball or behind it
    let (x, near) = (wave(turned), wave(turned + 0.25));
    let depth = if near > -0.1 { -49.0 } else { 26.0 };
    let mut ends = Tool::sized(Place::facing(behind(mid, depth), lean), k);
    let knot = (43.0 * x, 14.0 - 11.0 * near);
    let off = if x >= 0.0 { 1.0 } else { -1.0 };
    for (rise, phase) in [(0.5, 0.0), (-0.5, 0.35)] {
        ribbon(&mut ends, knot, (off, rise), 42.0, b + phase);
    }
    ends.dot(knot, 7.5, mix(CLOTH, INK, 0.12));
    fx.tool(ends);
    let mut band = Tool::sized(Place::facing(behind(mid, -46.0), lean), k);
    let u = |i: i32| f64::from(i) / 6.0;
    let round: Vec<(f64, f64)> = (-6..=6)
        .map(|i| over(u(i)))
        .chain((-6..=6).rev().map(|i| under(u(i))))
        .collect();
    band.slab(&round, CLOTH);
    for i in 0..10 {
        let at = turned + f64::from(i) / 10.0;
        let (x, near) = (wave(at), wave(at + 0.25));
        if near > 0.25 {
            let (p, q) = (over(0.95 * x), under(0.95 * x));
            let y = lerp(p.1, q.1, if i % 2 == 0 { 0.32 } else { 0.7 });
            band.oval((lerp(p.0, q.0, 0.5), y), 5.0 * near, 5.0, WHITE).flat();
        }
    }
    fx.tool(band);
}

/// One end of the cloth on the page of `t`: from `knot` toward `way` (its slope), `long`, wider and wider, cut in at its tip
/// like a swallow's tail; it flaps by `b`.
fn ribbon(t: &mut Tool, knot: (f64, f64), way: (f64, f64), long: f64, b: f64) {
    let at = |u: f64| {
        let flap = 9.0 * u * wave(b - 0.6 * u);
        (knot.0 + long * u * way.0, knot.1 + long * u * way.1 + flap)
    };
    let half = |u: f64| 3.5 + 6.5 * u;
    let u = |i: i32| f64::from(i) / 4.0;
    let tip = at(0.8);
    let edge: Vec<(f64, f64)> = (0..=4)
        .map(|i| (at(u(i)).0, at(u(i)).1 + half(u(i))))
        .chain([tip])
        .chain((0..=4).rev().map(|i| (at(u(i)).0, at(u(i)).1 - half(u(i)))))
        .collect();
    t.slab(&edge, CLOTH);
    for (u, r) in [(0.32, 2.8), (0.66, 4.0)] {
        t.oval(at(u), r, r, WHITE).flat();
    }
}

/// The cloth by itself, `long`, waving along the page of `place` from its middle on.
fn loose(fx: &mut Fx, place: Place, long: f64, wide: f64, b: f64) {
    let at = |u: f64| (long * (u - 0.5), 8.0 * wave(1.1 * u - 1.6 * b));
    let u = |i: i32| f64::from(i) / 8.0;
    let mut t = Tool::new(place);
    let round: Vec<(f64, f64)> = (0..=8)
        .map(|i| (at(u(i)).0, at(u(i)).1 + wide))
        .chain((0..=8).rev().map(|i| (at(u(i)).0, at(u(i)).1 - wide)))
        .collect();
    t.slab(&round, CLOTH);
    for i in 0..6 {
        let p = at((f64::from(i) + 0.6) / 6.2);
        let off = if i % 2 == 0 { 0.42 } else { -0.42 };
        t.oval((p.0, p.1 + off * wide), 0.32 * wide, 0.32 * wide, WHITE).flat();
    }
    fx.tool(t);
}

// ---- No peeking

/// When the rope has the other one, and when it lets it go again.
const HANGS: (f64, f64) = (-2.1, 0.62);

/// Who whacks whom: from which floor point to which.
struct Whack {
    from: (f64, f64),
    to: (f64, f64),
    foe: usize,
}

impl Whack {
    fn of(s: &Scene, p: &Played) -> Option<Whack> {
        let told = p.told("whack")?;
        let &[from, to] = told.sq.as_slice() else { return None };
        Some(Whack {
            from: s.at(from),
            to: s.at(to),
            foe: *told.who.first()?,
        })
    }

    fn way(&self) -> f64 {
        angle(self.from, self.to)
    }
}

/// The Marimba staggers about with its eyes shut, and lunges. The other one hangs on a rope, and flies up on it.
fn at_the_party(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(w) = Whack::of(s, p) else { return Body::SAME };
    let (way, far) = (w.way(), dist(w.from, w.to));
    let side = dmath::cos(way);
    if who == p.who {
        let k = there(b, -3.8, -0.5, 0.4);
        let out = (far - 150.0).max(-14.0);
        let goes = out * (ei(seg(b, -0.32, 0.0)) - eo(seg(b, 0.3, 0.9))) - 26.0 * hop(b, -1.0, -0.2);
        let (x, y) = polar((0.0, 0.0), way, goes);
        let leans = 15.0 * side * (ei(seg(b, -0.3, 0.0)) - eo(seg(b, 0.25, 0.8))) - 14.0 * side * hop(b, -1.0, -0.15);
        return Body {
            by: (x + 17.0 * k * wave(0.5 * b), y + 12.0 * k * wave(0.5 * b + 0.25), 0.0),
            roll: 15.0 * k * wave(0.5 * b + 0.12) + leans,
            ..Body::SAME
        };
    }
    if who != w.foe {
        return Body::SAME;
    }
    const LONG: f64 = 125.0;
    let swings = if b < 0.0 {
        0.10 * wave(0.5 * b) * seg(b, HANGS.0, HANGS.0 + 0.5)
    } else {
        0.95 * bump(seg(b, 0.0, HANGS.1))
    };
    let lifted = 30.0 * spring(seg(b, HANGS.0, HANGS.0 + 0.5)) * (1.0 - ei(seg(b, HANGS.1, HANGS.1 + 0.16)));
    let (x, y) = polar((0.0, 0.0), way, LONG * dmath::sin(swings));
    let lands = hop(b, HANGS.1 + 0.14, HANGS.1 + 0.5);
    Body {
        by: (x, y, lifted + LONG * (1.0 - dmath::cos(swings))),
        roll: -swings.to_degrees() * side,
        squash: (1.0 + 0.22 * lands, 1.0 - 0.28 * lands),
        ring: 1.0 - 0.5 * seg(b, HANGS.0, HANGS.0 + 0.4) * (1.0 - seg(b, HANGS.1, HANGS.1 + 0.2)),
        ..Body::SAME
    }
}

fn no_peeking(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(w) = Whack::of(s, p) else { return };
    let (age, seed, way) = (b * s.beat, u64::from(p.sn), w.way());
    let me = s.mid(p.who);
    let leans = at_the_party(s, p, b, p.who).roll;
    tied(fx, me, leans, 0.2, there(b, -3.95, 1.5, 0.25), b);
    // its mallet waves about, goes back, and comes down
    let hand = (
        me.0 + 30.0 * dmath::cos(way),
        me.1 + 30.0 * dmath::sin(way),
        me.2 + 14.0,
    );
    let hits = (
        w.to.0 - 20.0 * dmath::cos(way),
        w.to.1 - 20.0 * dmath::sin(way),
        MID + 52.0,
    );
    let there_to = (dist((hand.0, hand.1), (hits.0, hits.1)), hits.2 - hand.2);
    let down = dmath::atan2(there_to.1, there_to.0.max(12.0));
    let points = |b: f64| {
        let waves = 1.5 + 0.55 * wave(0.5 * b);
        let up = lerp(waves, 2.45, eo(seg(b, -1.0, -0.4)));
        let hit = lerp(up, down, ei(seg(b, -0.2, 0.0)));
        lerp(hit, 1.5, eo(seg(b, 0.25, 0.9)))
    };
    let dir = |a: f64| {
        let flat = dmath::cos(a);
        (flat * dmath::cos(way), flat * dmath::sin(way), dmath::sin(a))
    };
    let long = (there_to.0 * there_to.0 + there_to.1 * there_to.1)
        .sqrt()
        .clamp(70.0, 112.0);
    let k = there(b, -3.7, 1.3, 0.3);
    if k > 0.05 {
        mallet(fx, hand, dir(points(b)), long, k);
    }
    if (-0.2..0.16).contains(&b) {
        let head = |b: f64| {
            let d = dir(points(b));
            moved(hand, (d.0 * long, d.1 * long, d.2 * long))
        };
        let pts: Vec<P3> = (0..=8).map(|i| head(b.min(0.0) - 0.16 + 0.02 * f64::from(i))).collect();
        fx.trail(&pts, 40.0, WHITE, 0.8 * (1.0 - seg(b, 0.0, 0.16)));
    }
    let ((x, y, h), rolls) = (s.mid(w.foe), at_the_party(s, p, b, w.foe).roll);
    // a rope comes down out of the sky, and there it hangs, a piñata: two more paper cones on every beat
    let low = 760.0 * (1.0 - eo(seg(b, -2.9, HANGS.0))) + 760.0 * ei(seg(b, HANGS.1 - 0.02, 1.15));
    if s.there(w.foe) && low < 700.0 {
        let lean = rolls.to_radians();
        let top = moved(crown((x, y, h), lean, 41.0), (0.0, 0.0, low));
        let pts: Vec<(P3, f64)> = (0..=9)
            .map(|i| (between(top, (w.to.0, w.to.1, 900.0), f64::from(i) / 9.0), 4.6))
            .collect();
        fx.pipe(&pts, ROPE, 0.0);
        let mut loop_of_it = Tool::new(Place::facing(behind(top, -4.0), lean));
        loop_of_it
            .dot((0.0, 3.0), 10.0, ROPE)
            .dot((0.0, 3.0), 4.5, [120.0, 82.0, 48.0]);
        fx.tool(loop_of_it);
    }
    if b < 0.0 {
        let pops = [-1.0, -3.0, -2.0, -2.0, -3.0];
        let grown = pops.map(|at| spring(seg(b, at - 0.12, at + 0.4)));
        cones(fx, (x, y, h), rolls, grown);
        return;
    }
    // WHACK: the paper bursts off it
    let (at, _) = s.side(w.foe, w.from);
    let at = up((at.0, at.1), MID + 44.0);
    fx.blow(at, Some(way), SUN, 1.35, age, seed);
    let mid = up(w.to, MID + 34.0);
    confetti(fx, mid, age, 7, 380.0, seed);
    cloud(fx, mid, 84.0, 8, mix(PINK, WHITE, 0.45), seg(b, 0.0, 0.9), p.sn);
    for (i, col) in PARTY.into_iter().enumerate() {
        if let Some(u) = after(b, 0.0, 1.0 + 0.1 * i as f64) {
            let ang = cone_angle(i);
            let (dx, dz) = (dmath::cos(ang), dmath::sin(ang));
            let out = 60.0 + 150.0 * eo(u);
            let from = (mid.0 + dx * out + 30.0 * u * dmath::cos(way), mid.1 + 20.0);
            let high = mid.2 + dz * out * 0.75 + 120.0 * u - 330.0 * u * u;
            if high > 6.0 {
                let mut t = Tool::sized(
                    Place::facing(up(from, high), 7.0 * u * dx.signum()),
                    1.15 * (1.0 - ei(u)),
                );
                cone(&mut t, dmath::PI / 2.0, -26.0, 30.0, 17.0, col, PARTY[(i + 1) % 5]);
                fx.tool(t);
            }
        }
    }
}

/// Which way cone `i` of the five points on the page, radians.
fn cone_angle(i: usize) -> f64 {
    dmath::PI / 2.0 + dmath::TAU * i as f64 / 5.0
}

/// The paper cones of a piñata round the ball with its middle at `mid`, which leans by `roll` degrees, each `grown` (0 to 1).
fn cones(fx: &mut Fx, mid: P3, roll: f64, grown: [f64; 5]) {
    let mut t = Tool::new(Place::facing(behind(mid, 34.0), roll.to_radians()));
    for (i, k) in grown.into_iter().enumerate().filter(|g| g.1 > 0.05) {
        cone(
            &mut t,
            cone_angle(i),
            28.0,
            40.0 + 58.0 * k,
            21.0,
            PARTY[i],
            PARTY[(i + 1) % 5],
        );
    }
    fx.tool(t);
}

/// One of them on the page of `t`: at angle `ang` from `foot` to `tip`, `wide` at its foot, striped in two colours, paper strips
/// at its tip.
fn cone(t: &mut Tool, ang: f64, foot: f64, tip: f64, wide: f64, col: V3, other: V3) {
    let (c, s) = (dmath::cos(ang), dmath::sin(ang));
    let at = |far: f64, off: f64| (far * c - off * s, far * s + off * c);
    let band = |u: f64| (lerp(foot, tip, u), lerp(wide, 3.0, u));
    for k in [-0.5, 0.0, 0.5] {
        t.rod(
            at(tip, 0.0),
            at(tip + 15.0, 13.0 * k),
            2.6,
            if k == 0.0 { WHITE } else { other },
        );
    }
    for (a, z, col) in [(0.0, 0.36, col), (0.36, 0.66, other), (0.66, 1.0, col)] {
        let ((x0, w0), (x1, w1)) = (band(a), band(z));
        t.slab(&[at(x0, -w0), at(x1, -w1), at(x1, w1), at(x0, w0)], col);
    }
}

/// Its party mallet: a striped stick from `hand` on toward `way`, `long` to the middle of its big woolly head.
fn mallet(fx: &mut Fx, hand: P3, way: P3, long: f64, k: f64) {
    let mut t = Tool::sized(Place::axis(hand, way), k);
    t.rod((-24.0, 0.0), (long, 0.0), 6.5, PAPER);
    for i in 0..4 {
        let x = -18.0 + f64::from(i) * (long + 4.0) / 4.0;
        t.slab(&[(x, -6.8), (x + 7.0, 6.8), (x + 17.0, 6.8), (x + 10.0, -6.8)], PINK);
    }
    t.dot((long, 0.0), 25.0, TEAL)
        .taper(
            &[(long - 13.0, -17.0), (long + 2.0, 0.0), (long - 5.0, 21.0)],
            2.6,
            2.6,
            mix(TEAL, INK, 0.28),
        )
        .taper(
            &[(long + 3.0, -21.0), (long + 15.0, -2.0), (long + 9.0, 18.0)],
            2.6,
            2.6,
            mix(TEAL, INK, 0.28),
        )
        .dot((long - 9.0, 10.0), 6.0, mix(TEAL, WHITE, 0.7));
    fx.tool(t);
}

/// How long a sweet rolls until it lies still.
const ROLLS: f64 = 0.8;

fn sweet_on_the_floor(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let &[from, to] = it.came.sq.as_slice() else { return };
    let (from, to, out) = (s.at(from), s.at(to), b - it.goes);
    let col = [PINK, SUN, TEAL][it.came.n as usize % 3];
    let eater = it.all("eaten").next().and_then(|t| t.who.first().copied());
    // out of it, two hops, and it lies there and hops on every beat
    let u = seg(b, 0.02, ROLLS);
    let hops = 80.0 * bump(seg(u, 0.0, 0.5)) + 30.0 * bump(seg(u, 0.5, 0.8)) + 10.0 * bump(seg(u, 0.8, 1.0));
    let beat = b.rem_euclid(1.0);
    let waits = if u >= 1.0 { 15.0 * hop(beat, 0.0, 0.42) } else { 0.0 };
    let off = if to.0 >= from.0 { 1.0 } else { -1.0 };
    let place = up(along(from, to, eo(u)), 23.0 + 50.0 * (1.0 - u) + hops + waits);
    let roll = off * 8.0 * (1.0 - eo(u)) + 0.14 * wave(0.5 * b) + 0.1 * off;
    if out <= 0.0 {
        fx.pool((place.0, place.1), 62.0, col, 0.75 * u);
        sweet(fx, place, roll, 1.2 * (0.4 + 0.6 * eo(4.0 * u)), col);
        return;
    }
    match eater {
        // into its glass it goes
        Some(who) if s.there(who) => {
            let ((x, y, h), u) = (s.mid(who), seg(out, 0.0, 0.2));
            if u < 1.0 {
                sweet(
                    fx,
                    between(place, behind((x, y, h + 20.0), -60.0), u),
                    5.0 * u,
                    1.2 - 0.7 * u,
                    col,
                );
            }
            let gone = out - 0.18;
            if let Some(u) = after(b, it.goes + 0.18, 0.8) {
                fx.ring3((x, y, h - 20.0 + 40.0 * u), 46.0 + 22.0 * eo(u), 8.0, HEALTHY, 1.0 - u);
                fx.lit((x, y + 30.0, h + 30.0), HEALTHY, 1.6 * (1.0 - u), 90.0);
                fx.pool((x, y), 90.0, HEALTHY, 1.0 - u);
            }
            fx.sparks((x, y, h + 30.0), HEALTHY, 16, gone * s.beat, it.id.into());
        }
        // nobody wanted it: it pops
        _ => {
            let u = seg(out, 0.0, 0.3);
            if u < 1.0 {
                sweet(
                    fx,
                    up((place.0, place.1), place.2 + 40.0 * eo(u)),
                    6.0 * u,
                    1.2 + 0.4 * u,
                    col,
                );
            } else {
                let age = (out - 0.3) * s.beat;
                fx.star(up((place.0, place.1), 60.0), 30.0, col, age, it.id.into());
                fx.chips(
                    up((place.0, place.1), 60.0),
                    None,
                    age,
                    0.7,
                    9,
                    230.0,
                    col,
                    it.id.into(),
                );
            }
        }
    }
}

/// A wrapped sweet with its middle at `at`.
fn sweet(fx: &mut Fx, at: P3, roll: f64, size: f64, col: V3) {
    let mut t = Tool::sized(Place::facing(at, roll), size);
    let pale = mix(col, WHITE, 0.45);
    for side in [-1.0, 1.0] {
        t.slab(
            &[
                (13.0 * side, 4.0),
                (35.0 * side, 15.0),
                (30.0 * side, 0.0),
                (35.0 * side, -15.0),
                (13.0 * side, -4.0),
            ],
            pale,
        );
    }
    t.dot((0.0, 0.0), 19.0, col)
        .taper(&[(-7.0, 15.0), (-2.0, 0.0), (-7.0, -15.0)], 3.4, 3.4, WHITE)
        .taper(&[(8.0, 14.0), (13.0, 0.0), (8.0, -14.0)], 3.0, 3.0, WHITE)
        .dot((-10.0, 8.0), 3.2, WHITE)
        .hot();
    fx.tool(t);
}

/// Whoever has eaten a sweet gulps, and glows green.
fn gulps(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let ate = |t: &Told| t.who.first() == Some(&who);
    if !it.all("eaten").any(ate) {
        return Body::SAME;
    }
    let out = b - it.goes - 0.16;
    let (gulp, green) = (hop(out, 0.0, 0.45), hop(out, -0.05, 1.0));
    Body {
        squash: (1.0 + 0.2 * gulp, 1.0 - 0.12 * gulp),
        tint: dyed(s.color(who), HEALTHY, 0.8 * green),
        glow: 0.22 * green,
        ..Body::SAME
    }
}

// ---- YOUR TURN

/// When it pulls the cloth off, and when it throws it.
const OFF: f64 = -2.4;
const THROWS: f64 = -0.9;

/// It turns with the cloth over its head, and throws it.
fn twirls(b: f64) -> Body {
    let k = there(b, OFF, THROWS + 0.2, 0.3);
    let throws = hop(b, THROWS - 0.15, THROWS + 0.5);
    Body {
        by: (9.0 * k * wave(1.5 * b), 7.0 * k * wave(1.5 * b + 0.25), 0.0),
        roll: 9.0 * k * wave(1.5 * b),
        squash: (1.0 - 0.1 * throws, 1.0 + 0.14 * throws),
        ..Body::SAME
    }
}

fn your_turn(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.told("blindfold").and_then(|t| t.who.first().copied()) else {
        return;
    };
    let me = s.mid(p.who);
    if b < OFF {
        tied(fx, me, 0.0, 0.2, spring(seg(b, -3.95, -3.5)), b);
        return;
    }
    let over = up((me.0, me.1), me.2 + MID + 26.0);
    let turns = 1.5 * b;
    if b < THROWS {
        // round and round over its head
        let k = spring(seg(b, OFF, OFF + 0.4));
        let ang = dmath::TAU * turns;
        let mid = polar((over.0, over.1), ang, 44.0 * k);
        loose(fx, Place::level(up(mid, over.2), ang), 40.0 + 56.0 * k, 13.0, b);
        fx.arc3(over, 74.0, ang - 2.4, ang - 0.3, 9.0, WHITE, 0.55 * k);
    } else if b < 0.0 {
        let (x, y, h) = s.mid(foe);
        let fly = Throw::new(over, behind((x, y, h + 10.0), -46.0), 80.0).in_view(s, 30.0);
        let u = seg(b, THROWS, 0.0);
        fx.trail(&fly.trail(u, 0.35), 26.0, CLOTH, 0.5);
        loose(fx, Place::axis(fly.at(u), fly.way(u)), 96.0, 13.0, 2.0 * b);
    }
}

/// How often it has been spun round `b` beats after the cloth has been tied.
fn spun(b: f64) -> f64 {
    3.5 * eo(b / 1.3)
}

/// Its turn under the cloth.
struct Blind<'a> {
    /// The squares it feels its way over, its own first.
    way: &'a [Sq],
    /// When its big beat is, and when it starts, in beats after the cloth came.
    big: f64,
    starts: f64,
    /// Whom it whacks: that one's square.
    finds: Option<Sq>,
}

impl Blind<'_> {
    fn of(it: &Stay) -> Option<Blind<'_>> {
        let (gropes, whack) = (it.all("gropes").next()?, it.all("whack").next()?);
        Some(Blind {
            way: &gropes.sq,
            big: whack.b,
            starts: gropes.b,
            finds: whack.sq.get(1).copied(),
        })
    }

    /// Which way it feels at beat `b`: it turns before each step.
    fn feels(&self, s: &Scene, b: f64) -> f64 {
        let n = self.way.len() - 1;
        let at = |i: usize| s.at(self.way[i]);
        let step = |k: usize| angle(at(k - 1), at(k));
        let mut way = if n > 0 { step(1) } else { dmath::PI / 2.0 };
        // (the last step ends a beat before the big one)
        for k in 2..=n {
            let sets_off = self.big - 2.0 - (n - k) as f64;
            way = turned(way, step(k), eo(seg(b, sets_off - 0.2, sets_off + 0.2)));
        }
        match self.finds {
            Some(q) => turned(way, angle(at(n), s.at(q)), eo(seg(b, self.big - 0.9, self.big - 0.5))),
            None => way,
        }
    }
}

/// Whoever has the cloth over its eyes: spun round like a top, giddy, on tiptoe, and round itself as it hits nothing.
fn in_the_dark(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return tiptoes(s, it, b, who);
    }
    let spins = there(b, -0.02, 1.3, 0.25);
    let giddy = seg(b, 0.9, 1.4) * (1.0 - seg(b, it.goes - 0.2, it.goes + 0.2));
    let mut all = Body {
        by: (12.0 * spins * wave(1.6 * b), 9.0 * spins * wave(1.6 * b + 0.25), 0.0),
        turn: 360.0 * spun(b),
        roll: 13.0 * spins * wave(1.6 * b) + 7.0 * giddy * wave(0.5 * b),
        ..Body::SAME
    };
    let Some(blind) = Blind::of(it) else { return all };
    let (after_it, side) = (b - blind.big, dmath::cos(blind.feels(s, b)));
    // it leans back from what may be there
    let feels = there(b, blind.starts - 0.3, blind.big - 0.4, 0.3);
    all.roll -= 9.0 * feels * (3.0 * side + 0.5).clamp(-1.0, 1.0);
    if blind.finds.is_none() {
        // the swing takes it round, and over it goes
        all.turn += 360.0 * eo(seg(after_it, -0.12, 0.5));
        let falls = ei(seg(after_it, 0.3, 0.55)) * (1.0 - eo(seg(after_it, 0.95, 1.3)));
        all.roll += 78.0 * falls;
        all.squash = (1.0 + 0.14 * falls, 1.0 - 0.2 * falls);
    } else {
        let hits = hop(after_it, -0.2, 0.35);
        all.roll += 15.0 * hits * side;
    }
    all
}

/// Whoever is near it stands aside on tiptoe while it feels about.
fn tiptoes(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let (Some(blind), Some(&foe)) = (Blind::of(it), it.came.who.first()) else {
        return Body::SAME;
    };
    let near = 1.0 - seg(dist(s.foot(who), s.foot(foe)), 180.0, 330.0);
    let k = near * there(b, blind.starts - 0.2, blind.big, 0.4);
    Body {
        by: (0.0, 0.0, 15.0 * k * wave(b).abs()),
        squash: (1.0 - 0.12 * k, 1.0 + 0.1 * k),
        ..Body::SAME
    }
}

fn blindfolded(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    if !s.there(foe) {
        return;
    }
    let (mid, out) = (s.mid(foe), b - it.goes);
    let foot = (mid.0, mid.1);
    let (age, seed) = (b * s.beat, u64::from(it.id));
    let leans = in_the_dark(s, it, b, foe).roll;
    // a knot, pulled tight, and off it goes
    fx.blow(behind((mid.0, mid.1, mid.2 + 14.0), -60.0), None, CLOTH, 1.3, age, seed);
    confetti(fx, (mid.0, mid.1, mid.2 + 30.0), age, 5, 320.0, seed);
    fx.dust(foot, 78.0, seg(b, 0.05, 1.2), seed);
    let spins = there(b, 0.02, 1.35, 0.3);
    if spins > 0.0 {
        for (i, h) in [16.0, 44.0, 74.0].into_iter().enumerate() {
            let ang = dmath::TAU * (1.4 * spun(b) + f64::from(i as u32) / 3.0);
            fx.arc3(
                up(foot, h),
                62.0 + 5.0 * i as f64,
                ang,
                ang + 2.3,
                9.0,
                if i == 1 { CLOTH } else { WHITE },
                0.85 * spins,
            );
        }
    }
    let blind = Blind::of(it);
    let turned = 0.2 + spun(b);
    let round = blind.as_ref().filter(|w| w.finds.is_none());
    let turned = turned + round.map_or(0.0, |w| eo(seg(b - w.big, -0.12, 0.5)));
    if out < 0.0 {
        tied(fx, mid, leans, turned, 1.0, b);
    } else if out < 1.0 {
        // it drops off, and lies there for a moment
        let u = seg(out, 0.0, 0.35);
        let k = 1.0 - seg(out, 0.75, 1.0);
        let at = (foot.0 + 14.0, foot.1 + 52.0, lerp(mid.2 + 10.0, 9.0, ei(u)));
        loose(fx, Place::facing(at, 0.5 * (1.0 - u)), 74.0 * k, 11.0 * k, 0.4 * u);
    }
    dizzy(
        fx,
        s.top(foe),
        0.6 * b,
        there(b, 0.9, blind.as_ref().map_or(it.goes, |w| w.starts + 0.6), 0.3),
        SUN,
    );
    let Some(blind) = blind else { return };
    let k = there(b, blind.starts - 0.45, it.goes + 0.5, 0.25);
    if k < 0.05 {
        return;
    }
    // it has the mallet now: its woolly head goes tap, tap, tap from side to side
    let way = blind.feels(s, b);
    let ready = seg(b, blind.big - 0.7, blind.big - 0.3);
    let across = way + dmath::PI / 2.0;
    let grip = |foot: (f64, f64), way: f64| polar(polar(foot, way, 44.0), across, 30.0);
    let tip = |b: f64, foot: (f64, f64)| {
        let way = blind.feels(s, b);
        let to = way + 0.45 * wave(b + 0.25);
        up(polar(grip(foot, way), to, 62.0), 24.0 + 24.0 * wave(2.0 * b).abs())
    };
    for i in 0..8 {
        let at = blind.starts - 0.25 + 0.5 * f64::from(i);
        if let Some(u) = after(b, at, 0.45).filter(|_| at < blind.big - 0.7) {
            let p = tip(at, s.foot_at(foe, it.from + at * s.beat));
            fx.floor()
                .ring((p.0, p.1), 16.0 + 24.0 * eo(u), 6.0, WHITE, 0.9 * (1.0 - u));
        }
    }
    let after_it = b - blind.big;
    // round itself, or down on whom it has found
    let sweeps = match blind.finds {
        Some(_) => way,
        None => way - dmath::TAU * (1.0 - eo(seg(after_it, -0.12, 0.45))),
    };
    let high = match blind.finds {
        Some(_) => lerp(150.0, 10.0, ei(seg(after_it, -0.18, 0.0))),
        None => 30.0,
    };
    let hits = up(
        polar(foot, sweeps, lerp(120.0, 96.0, ei(seg(after_it, -0.18, 0.0)))),
        mid.2 + high,
    );
    let to = between(tip(b, foot), hits, ready);
    let hand = between(
        up(grip(foot, way), mid.2 - 2.0),
        up(polar(foot, sweeps, 40.0), mid.2 + 14.0),
        ready,
    );
    let points = (to.0 - hand.0, to.1 - hand.1, to.2 - hand.2);
    let long = (points.0 * points.0 + points.1 * points.1 + points.2 * points.2).sqrt();
    mallet(fx, hand, points, long.clamp(50.0, 112.0), k);
    // the other hand feels about before it, until both take hold of the stick
    let feels = up(
        polar(polar(foot, way, 74.0), across, -34.0 + 12.0 * wave(0.5 * b)),
        mid.2 + 12.0 + 9.0 * wave(b),
    );
    let other = between(feels, behind(hand, 6.0), ready);
    let turned = lerp(way, sweeps, ready);
    for (side, to, open) in [(-1.0, other, 1.0 - ready), (1.0, hand, 0.0)] {
        let from = polar(polar(foot, turned, 24.0), turned + dmath::PI / 2.0, 27.0 * side);
        arm(fx, up(from, mid.2 + 2.0), to, mix(s.color(foe), WHITE, 0.25), open, k);
    }
    match blind.finds {
        Some(q) => {
            let at = along(foot, s.at(q), 0.6);
            fx.blow(up(at, MID + 26.0), Some(way), CLOTH, 1.1, after_it * s.beat, seed + 9);
        }
        None => {
            // thin air
            let swept = eo(seg(after_it, -0.12, 0.45));
            let fades = 1.0 - seg(after_it, 0.3, 0.75);
            if swept > 0.02 && fades > 0.0 {
                fx.blade(
                    up(foot, mid.2 + 20.0),
                    112.0,
                    way - dmath::TAU,
                    sweeps,
                    30.0,
                    WHITE,
                    fades,
                );
            }
            fx.dust(foot, 70.0, seg(after_it, 0.5, 1.4), seed + 4);
        }
    }
}

/// An arm in the colour `col` from the ball at `from` to its white glove at `to`, `k` of it there; `open` (0 to 1): the hand is
/// stretched out and its fingers are spread.
fn arm(fx: &mut Fx, from: P3, to: P3, col: V3, open: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let to = between(from, to, k);
    fx.pipe(
        &[
            (from, 7.0 * k),
            (between(from, to, 0.5), 6.5 * k),
            (between(from, to, 0.9), 6.0 * k),
        ],
        col,
        0.0,
    );
    // which way it points on the page
    let way = dmath::atan2(
        (to.2 - from.2) - (to.1 - from.1),
        std::f64::consts::SQRT_2 * (to.0 - from.0),
    );
    let mut glove = Tool::sized(Place::facing(behind(to, -10.0), 0.0), k);
    glove.dot((0.0, 0.0), 10.0, WHITE);
    if open > 0.3 {
        for spread in [-0.95, -0.32, 0.3, 0.9] {
            let (p, q) = (
                polar((0.0, 0.0), way + spread, 7.0),
                polar((0.0, 0.0), way + 0.8 * spread, 11.0 + 9.0 * open),
            );
            glove.rod(p, q, 4.0, WHITE);
        }
    }
    fx.tool(glove);
}

// ---- GRANDMA'S TURN

/// When she jumps off the Marimba, and when she goes back.
const JUMPS: f64 = -3.95;
const LEAVES: f64 = 0.6;

/// The way she takes it.
struct Led {
    foe: usize,
    /// The squares, its own first.
    way: Vec<(f64, f64)>,
    /// Which way the corner points, over the floor.
    corner: f64,
    /// The side of it she is on as she takes it along, and in the corner: 1 to the right of it.
    side: (f64, f64),
}

impl Led {
    fn of(s: &Scene, p: &Played) -> Option<Led> {
        let (grandma, corner) = (p.told("grandma")?, p.told("corner")?);
        let way: Vec<(f64, f64)> = grandma.sq.iter().map(|&q| s.at(q)).collect();
        let (first, last) = (*way.first()?, *way.last()?);
        let corner = f64::from(corner.n as u8) * dmath::TAU / 8.0;
        let inside = if dmath::cos(corner) > 0.0 { -1.0 } else { 1.0 };
        let leads = match last.0 - first.0 {
            x if x > 1.0 => 1.0,
            x if x < -1.0 => -1.0,
            _ => inside,
        };
        Some(Led {
            foe: *grandma.who.first()?,
            way,
            corner,
            side: (leads, inside),
        })
    }
}

/// How high her slipper is `b` beats from the big one: 0 as it hits, on every beat, 1 right up.
fn slipper_up(b: f64) -> f64 {
    let u = b.rem_euclid(1.0);
    match b {
        _ if b >= 0.0 => 0.7 * eo(seg(b, 0.2, 0.7)),
        _ if b >= -1.0 => eo(seg(b, -0.9, -0.55)) - ei(seg(b, -0.16, 0.0)),
        _ => eo(seg(u, 0.12, 0.6)) - ei(seg(u, 0.84, 1.0)),
    }
}

/// It trots along bent down, and stands in the corner with its back to everybody.
fn by_the_ear(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(led) = Led::of(s, p) else { return Body::SAME };
    if who == p.who {
        // up she goes, and there she is again
        let k = hop(b, JUMPS - 0.02, JUMPS + 0.5) + hop(b, 1.25, 1.7);
        return Body {
            squash: (1.0 + 0.12 * k, 1.0 - 0.2 * k),
            ..Body::SAME
        };
    }
    if who != led.foe {
        return Body::SAME;
    }
    let bent = seg(b, -3.05, -2.8) * (1.0 - seg(b, -0.45, -0.25));
    let smacks = (-3..0)
        .map(|k| hop(b, f64::from(k) - 0.02, f64::from(k) + 0.32))
        .fold(0.0, f64::max);
    let big = hop(b, -0.02, 0.55);
    let stands = seg(b, -0.4, -0.15) * (1.0 - seg(b, 0.95, 1.2));
    let (x, y) = polar((0.0, 0.0), led.corner, 13.0 * stands);
    // it sobs a little
    let sobs = 0.05 * wave(2.0 * b).abs() * there(b, 0.5, 1.1, 0.15);
    Body {
        by: (x, y, 0.0),
        roll: 17.0 * bent * led.side.0 + 3.5 * led.side.0 * bent * wave(b),
        turn: 180.0 * stands,
        squash: (
            1.0 + 0.10 * smacks + 0.34 * big + sobs,
            1.0 - 0.14 * smacks - 0.42 * big - sobs - 0.06 * bent,
        ),
        tint: dyed(s.color(who), [255.0, 96.0, 96.0], 0.55 * smacks.max(big)),
        ..Body::SAME
    }
}

fn grandmas_turn(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(led) = Led::of(s, p) else { return };
    let (age, seed) = (b * s.beat, u64::from(p.sn));
    let (lead, inside) = led.side;
    let ((x, y, h), leans) = (s.mid(led.foe), by_the_ear(s, p, b, led.foe).roll);
    // beside it: before it as she takes it along, and then on the open side of the corner
    let round = seg(b, -0.75, -0.3);
    let beside = |k: f64| {
        (
            x + lerp(92.0, 78.0, k) * lerp(lead, inside, k),
            y + 26.0 + 14.0 * bump(k),
        )
    };
    let stands = if lead == inside { beside(0.0) } else { beside(round) };
    if b < -3.0 {
        // off the Marimba and right across the stage
        let from = up(s.foot_at(p.who, p.one + JUMPS * s.beat), 2.0 * MID);
        let fly = Throw::new(from, up(stands, 0.0), 130.0).in_view(s, 60.0);
        let u = seg(b, JUMPS, -3.0);
        let she = Grandma {
            at: fly.at(u),
            faces: if stands.0 >= from.0 { 1.0 } else { -1.0 },
            lean: 0.9 * bump(u) * if stands.0 >= from.0 { 1.0 } else { -1.0 },
            raised: 1.0 - ei(seg(b, -3.16, -3.0)),
            size: 0.5 + 0.5 * eo(3.0 * u),
            ..Grandma::new(b)
        };
        fx.trail(&fly.trail(u, 0.4), 30.0, PINK, 0.4);
        she.draw(fx);
        return;
    }
    if b < 1.5 {
        let back = seg(b, LEAVES, 1.35);
        let trots = there(b, -2.9, -0.35, 0.1) * f64::from(u8::from(led.way.len() > 1));
        // a jump, to bring the big one down
        let jump = 62.0 * (eo(seg(b, -0.6, -0.2)) - ei(seg(b, -0.16, 0.02)));
        let home = s.top(p.who);
        let fly = Throw::new(up(stands, 0.0), home, 120.0).in_view(s, 60.0);
        let at = if back > 0.0 {
            fly.at(back)
        } else {
            up(stands, jump + 9.0 * trots * wave(2.0 * b).abs())
        };
        let faces = if back > 0.0 {
            if home.0 >= stands.0 { 1.0 } else { -1.0 }
        } else {
            -lerp(lead, inside, round.round())
        };
        let trotting = trots > 0.5;
        let she = Grandma {
            at,
            // (she looks where she goes, and holds it behind her)
            faces: if trotting && back <= 0.0 { lead } else { faces },
            smacks: -lerp(lead, inside, round.round()),
            trots,
            raised: slipper_up(b),
            slipper: 1.0 + 1.25 * spring(seg(b, -0.95, -0.55)) * (1.0 - seg(b, 0.5, 0.8)),
            size: 1.0 - 0.75 * ei(back),
            lean: 0.5 * bump(back) * faces,
            ..Grandma::new(b)
        };
        // the ears nobody knew were there, and one of them is in her hand
        let grown = spring(seg(b, -3.05, -2.8)) * (1.0 - ei(seg(b, 0.95, 1.2)));
        let held = eo(seg(b, -3.0, -2.75)) * (1.0 - eo(seg(b, -0.78, -0.6)));
        let hand = (58.0 * lead, 6.0 + 9.0 * trots * wave(2.0 * b).abs());
        ears(fx, s, led.foe, by_the_ear(s, p, b, led.foe), grown, (lead, hand, held));
        she.draw(fx);
    }
    // smack, smack, smack
    for t in p.all("smack") {
        let age = (b - t.b) * s.beat;
        let at = behind((x + 24.0 * lead, y, h + 40.0), -40.0);
        fx.blow(at, None, PINK, 0.75, age, seed + (t.b + 9.0) as u64);
    }
    if b < 0.0 {
        return;
    }
    let at = behind((x + 22.0 * inside, y, h + 34.0), -48.0);
    fx.blow(at, None, CLOTH, 1.7, age, seed);
    fx.shock((x, y), 190.0, seg(age, 0.0, 0.45), PINK);
    fx.dust((x, y), 92.0, seg(age, 0.0, 0.7), seed);
    fx.chips(at, None, age, 0.8, 9, 300.0, mix(CLOTH, WHITE, 0.3), seed);
    // the mark it leaves
    let left = seg(b, 0.06, 0.12) * (1.0 - seg(b, 0.9, 1.15));
    if left > 0.0 {
        let mut mark = Tool::new(Place::facing(
            behind((x, y, h), -47.0),
            leans.to_radians() - 0.5 * inside,
        ));
        let red = mix(CLOTH, s.color(led.foe), 1.0 - left);
        mark.oval((0.0, 9.0), 12.0, 16.5, red)
            .flat()
            .oval((0.0, -18.0), 9.0, 8.5, red)
            .flat();
        fx.tool(mark);
    }
}

/// Her: white bun, round glasses, pink cardigan, half as high as she thinks she is.
struct Grandma {
    /// The floor point she stands on, and its height.
    at: P3,
    size: f64,
    /// Which way she looks: 1 to the right.
    faces: f64,
    /// Which way she smacks.
    smacks: f64,
    /// How much she leans, radians to the right.
    lean: f64,
    /// Her feet go by this, in beats.
    beat: f64,
    /// How much she trots.
    trots: f64,
    /// How high her slipper is, 0 to 1, and its size.
    raised: f64,
    slipper: f64,
}

impl Grandma {
    fn new(beat: f64) -> Grandma {
        Grandma {
            at: (0.0, 0.0, 0.0),
            size: 1.0,
            faces: 1.0,
            smacks: 1.0,
            lean: 0.0,
            beat,
            trots: 0.0,
            raised: 0.0,
            slipper: 1.0,
        }
    }

    fn draw(&self, fx: &mut Fx) {
        const SKIN: V3 = [252.0, 204.0, 168.0];
        const HAIR: V3 = [240.0, 240.0, 248.0];
        const WOOL: V3 = [255.0, 132.0, 184.0];
        const SKIRT: V3 = [92.0, 82.0, 172.0];
        if self.size < 0.1 {
            return;
        }
        let f = self.faces;
        let page = Place::facing(self.at, self.lean);
        let mut t = Tool::sized(page, self.size);
        // one slipper on, the other foot in its sock
        for (x, phase, shoe) in [(-7.0, 0.0, HAIR), (7.0, 0.5, CLOTH)] {
            let step = self.trots * wave(2.0 * self.beat + phase);
            let foot = (x + 9.0 * step, 4.0 + 7.0 * step.max(0.0));
            t.rod((x, 20.0), foot, 3.6, SKIN)
                .rod((foot.0 - 2.0, foot.1), (foot.0 + 5.0 * f, foot.1), 4.6, shoe);
        }
        t.slab(&[(-17.0, 13.0), (-11.0, 36.0), (11.0, 36.0), (17.0, 13.0)], SKIRT)
            .slab(
                &[
                    (-14.0, 27.0),
                    (-14.0, 47.0),
                    (-7.0, 54.0),
                    (7.0, 54.0),
                    (14.0, 47.0),
                    (14.0, 27.0),
                ],
                WOOL,
            )
            .rod((0.0, 29.0), (0.0, 50.0), 1.8, mix(WOOL, WHITE, 0.6));
        // the arm that holds the ear
        t.taper(
            &[
                (9.0 * self.smacks, 46.0),
                (22.0 * self.smacks, 47.0),
                (32.0 * self.smacks, 52.0),
            ],
            4.6,
            4.0,
            WOOL,
        )
        .dot((34.0 * self.smacks, 53.0), 5.4, SKIN);
        // her head: a bun, round glasses, and not amused
        t.dot((-7.0 * f, 88.0), 10.0, HAIR)
            .dot((-2.0 * f, 72.0), 18.0, HAIR)
            .dot((3.0 * f, 68.0), 15.5, SKIN);
        for x in [-3.5, 10.5] {
            let eye = (x * f, 70.0);
            t.dot(eye, 6.4, [64.0, 52.0, 84.0]).dot(eye, 4.7, WHITE).dot(
                (eye.0 + 1.4 * f, eye.1 - 0.6),
                2.3,
                [30.0, 22.0, 40.0],
            );
        }
        t.rod((-10.0 * f, 80.0), (0.0, 76.5), 2.2, [150.0, 146.0, 166.0])
            .rod((15.0 * f, 80.0), (7.0 * f, 76.5), 2.2, [150.0, 146.0, 166.0])
            .rod((1.0 * f, 59.0), (8.0 * f, 60.5), 1.8, [176.0, 60.0, 70.0]);
        fx.tool(t);
        // and the slipper over her head
        let a = lerp(2.05, 0.9, self.raised);
        let (c, s) = (dmath::cos(a), dmath::sin(a));
        let shoulder = (-8.0 * self.smacks, 46.0);
        let hand = (shoulder.0 - 30.0 * c * self.smacks, shoulder.1 + 32.0 * s);
        let world = |p: (f64, f64)| page.point((p.0 * self.size, p.1 * self.size));
        let mut arm = Tool::sized(Place::facing(behind(self.at, -8.0), self.lean), self.size);
        arm.taper(&[shoulder, hand], 4.8, 4.2, WOOL).dot(hand, 5.6, SKIN);
        fx.tool(arm);
        // (it points up and back, and comes down flat)
        let points = lerp(-0.25, 1.95, self.raised);
        let roll = self.lean - self.smacks * (points - dmath::PI / 2.0);
        slipper(
            fx,
            behind(world(hand), -14.0),
            roll,
            self.smacks,
            self.size * self.slipper,
        );
    }
}

/// Her red slipper, its heel in her hand at `at`, its toe up the page, a white pompom on it; `side`: which way it is trodden down.
fn slipper(fx: &mut Fx, at: P3, roll: f64, side: f64, size: f64) {
    const SOLE: V3 = [132.0, 22.0, 44.0];
    const INSIDE: V3 = [255.0, 158.0, 168.0];
    let mut t = Tool::sized(Place::facing(at, roll), size);
    t.taper(&[(0.0, -2.0), (-1.0 * side, 16.0), (0.0, 33.0)], 9.5, 14.0, SOLE)
        .taper(&[(0.0, -1.0), (-1.0 * side, 16.0)], 6.0, 8.0, INSIDE)
        .flat()
        .taper(&[(0.0, 25.0), (0.5 * side, 34.0)], 13.5, 13.0, CLOTH)
        .taper(&[(-12.0, 17.0), (0.0, 20.5), (12.0, 17.0)], 4.6, 4.6, WHITE)
        .dot((1.5 * side, 31.0), 6.6, WHITE);
    fx.tool(t);
}

/// Two ears on the ball of fighter `who`, `grown` so far (0 to 1); the one on the side `held.0` is pulled out to the hand at
/// `held.1` from the ball's middle, up the picture, `held.2` of the way.
fn ears(fx: &mut Fx, s: &Scene, who: usize, body: Body, grown: f64, held: (f64, (f64, f64), f64)) {
    if grown < 0.05 || !s.there(who) {
        return;
    }
    const EAR: V3 = [255.0, 190.0, 160.0];
    const FOLD: V3 = [214.0, 98.0, 96.0];
    // its outline and the fold in it: how far out, and up or down
    const RIM: [(f64, f64); 11] = [
        (0.0, -0.5),
        (0.16, -0.95),
        (0.42, -0.95),
        (0.58, -0.6),
        (0.76, -0.25),
        (1.0, 0.1),
        (1.04, 0.5),
        (0.9, 0.85),
        (0.58, 1.05),
        (0.24, 0.95),
        (0.0, 0.6),
    ];
    const CURL: [(f64, f64); 6] = [
        (0.2, 0.5),
        (0.5, 0.68),
        (0.76, 0.42),
        (0.66, 0.08),
        (0.36, -0.08),
        (0.36, -0.5),
    ];
    let (co, si) = (dmath::cos(body.roll.to_radians()), dmath::sin(body.roll.to_radians()));
    let mut t = Tool::new(Place::facing(behind(s.mid(who), -38.0), body.roll.to_radians()));
    for side in [-1.0, 1.0] {
        let root = (39.0 * body.squash.0 * side, 4.0 - 42.0 * (1.0 - body.squash.1));
        let hangs = (root.0 + 25.0 * side, root.1 + 5.0);
        let (x, y) = held.1;
        let hand = (x * co - y * si, x * si + y * co);
        let to = if side == held.0 {
            along(hangs, hand, held.2)
        } else {
            hangs
        };
        let to = along(root, to, grown);
        let long = dist(root, to).max(1.0);
        let out = ((to.0 - root.0) / long, (to.1 - root.1) / long);
        // (the farther it is pulled the narrower it is)
        let wide = 21.0 * grown * (25.0 / long).sqrt().clamp(0.75, 1.0);
        let on = |&(u, v): &(f64, f64)| {
            let (u, v) = (u * long, v * wide * side);
            (root.0 + u * out.0 - v * out.1, root.1 + u * out.1 + v * out.0)
        };
        let rim: Vec<(f64, f64)> = RIM.iter().map(on).collect();
        let curl: Vec<(f64, f64)> = CURL.iter().map(on).collect();
        let red = if side == held.0 { 0.35 * held.2 } else { 0.0 };
        t.slab(&rim, mix(EAR, [255.0, 96.0, 84.0], red))
            .taper(&curl, 2.8 * grown, 2.4 * grown, FOLD)
            .flat();
    }
    fx.tool(t);
}

// ---- CONGA LINE

/// Who is in the line at beat `b`, the Marimba first, and in which place `who` is.
fn line_at(p: &Played, b: f64) -> Vec<usize> {
    let told = p.told("kick").filter(|t| b >= t.b);
    let hops = || p.all("hop").rfind(|t| b >= t.b - 0.5);
    let told = told.or_else(hops).or_else(|| p.told("line"));
    let others = told.map_or(&[][..], |t| &t.who);
    std::iter::once(p.who).chain(others.iter().copied()).collect()
}

/// To the left with one hop, to the right with the next: from -1 to 1.
fn sways(b: f64) -> f64 {
    wave(0.5 * b + 0.25) * there(b, -3.1, 2.2, 0.3)
}

/// They sway all together; and as they are kicked they fly up like skittles.
fn in_the_line(p: &Played, b: f64, who: usize) -> Body {
    let line = line_at(p, b);
    let Some(place) = line.iter().position(|&v| v == who) else {
        return Body::SAME;
    };
    let sway = sways(b);
    let kicks = hop(b, -0.3, 0.5);
    let dances = Body {
        by: (13.0 * sway, 0.0, 0.0),
        roll: 15.0 * sway,
        squash: (1.0 - 0.06 * kicks, 1.0 + 0.08 * kicks),
        ..Body::SAME
    };
    if p.told("kick").is_none() {
        // (the Marimba is out, and the dance is over)
        return dances.part(1.0 - seg(b, -1.0, -0.6));
    }
    if place == 0 {
        // it dances on
        let on = there(b, 0.6, 2.4, 0.2) * wave(b).abs();
        return dances.and(Body::up(20.0 * on));
    }
    let flies = after(b, 0.0, 0.95 + 0.08 * place as f64);
    let (off, seed) = (if place % 2 == 0 { -1.0 } else { 1.0 }, p.sn * 7 + place as u32);
    let u = flies.unwrap_or(1.0);
    let lands = hop(b, 0.93, 1.3);
    let k = if b < 0.0 { 1.0 } else { 0.0 };
    dances.part(k).and(Body {
        by: (
            off * (34.0 + 22.0 * dice(seed, 1)) * bump(u),
            16.0 * bump(u) * (dice(seed, 2) - 0.5),
            (96.0 + 34.0 * dice(seed, 3)) * bump(u),
        ),
        roll: off * 360.0 * eo(u) * f64::from(u8::from(b >= 0.0)),
        squash: (1.0 + 0.24 * lands, 1.0 - 0.3 * lands),
        ..Body::SAME
    })
}

fn conga_line(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let line = line_at(p, b);
    let (age, seed) = (b * s.beat, u64::from(p.sn));
    // the floor lights up under them with every hop
    for t in p.all("hop") {
        let k = 1.0 - seg(b, t.b + 0.1, t.b + 1.0);
        if b < t.b - 0.05 || k <= 0.0 {
            continue;
        }
        for (i, &q) in t.sq.iter().enumerate() {
            fx.square(q, PARTY[(i + t.n as usize) % 5], 0.95 * k);
        }
    }
    let rolls = |v: usize| in_the_line(p, b, v).roll;
    // they hold on to the one in front
    let holds = seg(b, -3.12, -2.95) * (1.0 - seg(b, -0.2, -0.05));
    for w in line.windows(2).filter(|_| holds > 0.1) {
        let (a, c) = (s.mid(w[0]), s.mid(w[1]));
        let way = angle((c.0, c.1), (a.0, a.1));
        let across = way + dmath::PI / 2.0;
        for side in [-1.0, 1.0] {
            let from = up(polar(polar((c.0, c.1), way, 24.0), across, 27.0 * side), c.2 + 10.0);
            let to = up(polar(polar((a.0, a.1), way, -26.0), across, 27.0 * side), a.2 + 12.0);
            let to = between(from, to, holds);
            fx.pipe(
                &[(from, 7.0), (between(from, to, 0.5), 6.5), (to, 6.0)],
                mix(s.color(w[1]), WHITE, 0.25),
                0.0,
            );
            let mut glove = Tool::new(Place::facing(behind(to, -6.0), 0.0));
            glove.dot((0.0, 0.0), 10.0, WHITE);
            fx.tool(glove);
        }
    }
    // hats come down on all heads
    for (i, &v) in line.iter().enumerate().filter(|w| s.there(*w.1)) {
        let falls = seg(b, -3.95 + 0.05 * i as f64, -3.5);
        let off = if i == 0 { seg(b, 2.3, 2.6) } else { seg(b, 0.0, 1.3) };
        if falls <= 0.0 || off >= 1.0 {
            continue;
        }
        // (it sits a little askew)
        let roll = rolls(v).to_radians() + if i % 2 == 0 { 0.2 } else { -0.2 };
        let (_, y, h) = s.mid(v);
        let head = crown(s.mid(v), roll, 36.0 + 10.0 * hop(b, -3.5, -3.2));
        let on = moved(behind(head, -6.0), (0.0, 0.0, 260.0 * (1.0 - ei(falls))));
        if i > 0 && b >= 0.0 {
            // and off again, each its own way
            let d = |k: u64| dice(p.sn, 20 * i as u64 + k) - 0.5;
            let at = (
                on.0 + 150.0 * d(1) * off,
                y + 60.0 * d(2) * off,
                h + 38.0 + 210.0 * off - 330.0 * off * off,
            );
            if at.2 > 4.0 {
                hat(fx, at, roll + 9.0 * d(3) * off, 1.0 - ei(off), i);
            }
            continue;
        }
        hat(fx, on, roll, 1.0 - off, i);
    }
    // streamers as they set off
    if b < 0.0 {
        confetti(fx, up(s.foot(p.who), 130.0), (b + 3.0) * s.beat, 3, 260.0, seed);
        for (i, &v) in line.iter().enumerate().skip(1) {
            fx.dust(s.foot(v), 60.0, seg(b, -3.02, -2.2), seed + i as u64);
        }
    }
    if p.told("kick").is_none() {
        return;
    }
    // KICK
    for (i, &v) in line.iter().enumerate() {
        let k = eo(seg(b, -0.14, 0.0)) * (1.0 - ei(seg(b, 0.22, 0.5)));
        let winds = hop(b, -0.45, -0.1);
        if k <= 0.02 && winds <= 0.02 {
            continue;
        }
        let me = s.foot_at(v, s.t.min(p.one));
        let back = match (line.get(i + 1), i.checked_sub(1).map(|j| line[j])) {
            (Some(&next), _) => angle(me, s.foot_at(next, s.t.min(p.one))),
            (None, Some(front)) => angle(s.foot_at(front, s.t.min(p.one)), me),
            _ => 0.0,
        };
        leg(fx, me, back, k, winds);
    }
    if b < 0.0 {
        return;
    }
    for (i, w) in line.windows(2).enumerate() {
        let (a, c) = (s.foot_at(w[0], p.one), s.foot_at(w[1], p.one));
        let at = behind(up(along(a, c, 0.72), MID + 4.0), -64.0);
        fx.blow(
            at,
            Some(angle(a, c)),
            PARTY[i % 5],
            if line.len() == 2 { 1.8 } else { 1.45 },
            age,
            seed + i as u64,
        );
        confetti(fx, up(c, 70.0), age, 4, 330.0, seed + 3 * i as u64);
        fx.shock(c, 100.0, seg(age, 0.0, 0.4), PARTY[(i + 1) % 5]);
        fx.dust(c, 62.0, seg(b, 0.93, 1.7), seed + i as u64);
    }
}

/// A leg in a striped stocking and a big red boot, kicked out from the ball at floor point `foot` toward `way` by `k` (0 to 1);
/// `winds`: drawn in before.
fn leg(fx: &mut Fx, foot: (f64, f64), way: f64, k: f64, winds: f64) {
    let hip = up(polar(foot, way, 16.0), 26.0);
    let toe = up(polar(foot, way, 30.0 + 60.0 * k - 12.0 * winds), 20.0 + 26.0 * k);
    let knee = up(polar(foot, way, 24.0 + 30.0 * k), 38.0 + 8.0 * k);
    for (i, (p, q)) in [(hip, knee), (knee, toe)].into_iter().enumerate() {
        let pts: Vec<(P3, f64)> = (0..=2).map(|j| (between(p, q, f64::from(j) / 2.0), 8.0)).collect();
        fx.pipe(&pts, if i == 0 { WHITE } else { SKY }, 0.0);
    }
    let mut boot = Tool::new(Place::axis(toe, (dmath::cos(way), dmath::sin(way), 0.35)));
    boot.slab(
        &[
            (-8.0, -12.0),
            (-9.0, 15.0),
            (6.0, 15.0),
            (9.0, 4.0),
            (9.0, 26.0),
            (22.0, 27.0),
            (24.0, -12.0),
        ],
        CLOTH,
    )
    .slab(
        &[(17.0, -15.0), (17.0, 29.0), (25.0, 29.0), (25.0, -15.0)],
        [84.0, 30.0, 40.0],
    )
    .rod((-8.0, -11.0), (-9.0, 14.0), 3.4, WHITE);
    fx.tool(boot);
}

/// A party hat with its rim at `at`: a pointed cone with stripes that wind up it, a frill round its foot and a tuft of paper
/// strips on its tip. It is so high that it is a cone above the bar with the health as well.
fn hat(fx: &mut Fx, at: P3, roll: f64, size: f64, i: usize) {
    if size < 0.05 {
        return;
    }
    const WIDE: f64 = 25.0;
    const HIGH: f64 = 67.0;
    let (col, other) = (PARTY[i % 5], if i % 2 == 0 { WHITE } else { PINK });
    let mut t = Tool::sized(Place::facing(at, roll), size);
    for (k, x) in [-15.0, 15.0, -8.0, 8.0, 0.0].into_iter().enumerate() {
        let strip = PARTY[(i + 1 + k) % 5];
        t.rod((0.0, HIGH - 6.0), (x, HIGH + 12.0 - 0.6 * f64::abs(x)), 3.0, strip);
    }
    t.slab(&[(-WIDE, 0.0), (-2.5, HIGH), (2.5, HIGH), (WIDE, 0.0)], col);
    t.slab(
        &[
            (2.2 - WIDE, 0.0),
            (-1.5, HIGH - 3.0),
            (1.5, HIGH - 3.0),
            (WIDE - 2.2, 0.0),
        ],
        mix(col, INK, 0.08),
    )
    .flat();
    let edge = |y: f64| 2.5 + (WIDE - 2.5) * (1.0 - y / HIGH);
    for y in [5.0, 23.5, 42.0] {
        let (a, z) = (y, y + 8.5);
        t.slab(
            &[
                (-edge(a), a),
                (-edge(z), z),
                (edge(z + 11.0), z + 11.0),
                (edge(a + 11.0), a + 11.0),
            ],
            other,
        )
        .flat();
    }
    for k in -3..=3 {
        let x = f64::from(k) * 7.8;
        t.dot(
            (x, 0.12 * f64::abs(x) - 1.0),
            5.6,
            if k % 2 == 0 { other } else { PAPER },
        );
    }
    fx.tool(t);
}
