//! PAPER DOLLS: an enemy is folded up like a strip of paper, snip, snip, and pulled open: a chain of white copies that hold hands
//! with it. Whoever tears one hurts the real one.

use super::*;
use bf_picture::dive::tricks::Card;

const PAPER: V3 = [252.0, 250.0, 244.0];
const SHADE: V3 = [206.0, 208.0, 226.0];
const STEEL: V3 = [190.0, 202.0, 220.0];

/// When it is folded once more, and when the scissors cut.
const FOLDS: [f64; 3] = [-2.0, -1.72, -1.44];
const SNIPS: [f64; 2] = [-1.0, -0.5];

/// While it is a strip of paper it isn't a ball.
pub fn folded(p: &Played, b: f64, who: usize) -> Body {
    if Some(who) == p.foe() && (FOLDS[0]..0.0).contains(&b) {
        Body::HIDDEN
    } else {
        Body::SAME
    }
}

/// How wide the folded paper still is at beat `b`, against a ball.
fn narrow(b: f64) -> f64 {
    let mut w = 1.0;
    for (at, to) in FOLDS.into_iter().zip([0.52, 0.3, 0.2]) {
        w = lerp(w, to, eo(seg(b, at, at + 0.22)));
    }
    w
}

/// It is folded up, and cut.
pub fn cut_out(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let mid = s.mid(foe);
    let age = |z: f64| (b - z) * s.beat;
    if (FOLDS[0]..0.0).contains(&b) {
        let w = narrow(b);
        let shakes = 0.10 * SNIPS.map(|z| hop(b, z, z + 0.25)).iter().sum::<f64>();
        let place = Place::facing(mid, 0.05 * wave(0.5 * b) + shakes);
        let pulled = ei(seg(b, -0.12, 0.0));
        if w > 0.45 {
            fx.card(Card::paper(foe, place).squash(w, 1.0));
        }
        if w < 0.62 {
            // the pleats of the strip, light and dark
            let mut t = Tool::new(place);
            let half = 42.0 * w * (1.0 + pulled);
            const N: u32 = 6;
            for i in 0..N {
                let x = |j: u32| lerp(-half, half, f64::from(j) / f64::from(N));
                let up_down = |j: u32| if j.is_multiple_of(2) { 42.0 } else { 37.0 };
                let (l, r) = ((x(i), up_down(i)), (x(i + 1), up_down(i + 1)));
                t.slab(
                    &[(l.0, -l.1), (r.0, -r.1), (r.0, r.1), (l.0, l.1)],
                    if i % 2 == 0 { PAPER } else { SHADE },
                );
            }
            fx.tool(t);
        }
    }
    for at in FOLDS {
        if let Some(u) = after(b, at, 0.5) {
            for side in [-1.0, 1.0] {
                fx.puff(
                    (mid.0 + side * (30.0 + 26.0 * u), mid.1, mid.2 - 20.0),
                    14.0,
                    PAPER,
                    0.2 + 0.8 * u,
                    7,
                );
            }
        }
    }
    // snip, snip: great scissors, from the side where there is more room
    let comes = eo(seg(b, -1.45, -1.1)) * (1.0 - ei(seg(b, -0.3, 0.0)));
    if comes > 0.0 {
        let shuts = |z: f64| eo(seg(b, z - 0.3, z - 0.02)) * (1.0 - eo(seg(b, z + 0.06, z + 0.26)));
        let second = eo(seg(b, SNIPS[0] + 0.1, SNIPS[1] - 0.1));
        let side = if mid.0 > 0.5 * (s.geo.x0 + s.geo.x1()) {
            -1.0
        } else {
            1.0
        };
        let at = (
            mid.0 + side * lerp(260.0, 44.0, comes),
            mid.1 + 10.0,
            mid.2 + lerp(16.0, -16.0, second) + 40.0 * (1.0 - comes),
        );
        scissors(fx, at, side, 1.0 - SNIPS.map(shuts).iter().sum::<f64>().min(1.0));
    }
    for (i, z) in (0_u64..).zip(SNIPS) {
        fx.chips(up((mid.0, mid.1), 50.0), None, age(z), 0.8, 9, 230.0, PAPER, 30 + i);
    }
    fx.blow(mid, None, PALE, 0.7, b * s.beat, 6);
}

/// A great pair of scissors, its pivot at `at`: the handles lie on its `side`, the blades point the other way, `open` 0 to 1.
fn scissors(fx: &mut Fx, at: P3, side: f64, open: f64) {
    let mut t = Tool::new(Place::facing(at, 0.0));
    let a = 0.04 + 0.5 * open;
    for v in [-1.0, 1.0] {
        let on = |(x, y): (f64, f64)| {
            let (c, n) = (dmath::cos(a * v), dmath::sin(a * v));
            (side * (x * c - y * n), x * n + y * c)
        };
        // across the pivot its handle, and a blade
        t.taper(&[(0.0, 0.0), (34.0, 5.0 * v)].map(on), 11.0, 10.0, MAGENTA);
        let ring: Vec<(f64, f64)> = (0..=12)
            .map(|i| polar((56.0, 10.0 * v), dmath::TAU * f64::from(i) / 12.0, 19.0))
            .map(on)
            .collect();
        t.taper(&ring, 9.0, 9.0, MAGENTA);
        t.slab(
            &[(10.0, -8.0), (-80.0, -1.0 * v), (-70.0, 4.0 * v), (10.0, 8.0)].map(on),
            STEEL,
        )
        .metal();
    }
    t.dot((0.0, 0.0), 5.5, CHROME);
    fx.tool(t);
}

/// A paper copy: where it stands, and when it is torn, and by whom it is folded in then.
struct Copy {
    q: Sq,
    torn: Option<f64>,
    by: Option<usize>,
}

/// Its copies in their order.
fn copies(it: &Stay) -> Vec<Copy> {
    let torn = |q: Sq| it.all("rip").find(|t| t.sq.contains(&q));
    let copy = |&q: &Sq| Copy {
        q,
        torn: torn(q).map(|t| t.b),
        by: torn(q).and_then(|t| (t.n as usize).checked_sub(1)),
    };
    it.came.sq.iter().skip(1).map(copy).collect()
}

/// Where the floor takes a copy when it is folded up by Short cut, and how much it is pinched there.
fn folded_in(s: &Scene, it: &Stay, c: &Copy, foe: usize, b: f64) -> Option<(P3, f64)> {
    let (torn, by) = (c.torn?, c.by?);
    let steep = fold::steep((b - torn).min(0.0));
    if steep <= 0.0 {
        return None;
    }
    let (a, here) = (s.foot_at(by, it.from + torn * s.beat - 0.02), s.at(c.q));
    let (way, far) = (angle(a, here), dist(a, here));
    let further = |p: (f64, f64)| dist(a, p) > far + 40.0 && dist(polar(a, way, dist(a, p)), p) < 30.0;
    // (one that stands at the very end rides on its square)
    let last = !further(s.foot(foe)) && !it.all("rip").flat_map(|t| &t.sq).any(|&q| further(s.at(q)));
    let (before, c) = (((far / Geo::SQ).round() - 1.0) * Geo::SQ, dmath::cos(steep));
    Some(if last {
        (up(polar(a, way, before * c + Geo::SQ), 0.0), 0.0)
    } else {
        let ridge = up(polar(a, way, 50.0 + (before + 50.0) * c), 50.0 * dmath::sin(steep));
        (ridge, steep / 1.44)
    })
}

/// The chain: they stand there and hold hands, until they are torn.
pub fn hold_hands(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let was = s.at(it.came.sq[0]);
    let opens = seg(b, 0.0, 0.35);
    let k = eo(opens) + 0.12 * bump(opens);
    let ends = it.goes;
    let shut = ei(seg(b, ends, ends + 0.6));
    let all = copies(it);
    let mid = |i: usize| {
        if let Some(((x, y, h), _)) = folded_in(s, it, &all[i], foe, b) {
            return (x, y, h + 43.0);
        }
        let to = s.at(all[i].q);
        let (x, y) = (lerp(was.0, to.0, k), lerp(was.1, to.1, k));
        let h = 43.0 + 26.0 * bump(opens) + 2.0 * wave(0.5 * b + 0.33 * i as f64);
        (x, y, h)
    };
    let whole = |i: usize| all[i].torn.is_none_or(|t| b < t) && shut < 1.0;
    // their hands: each holds the next one's, and the first one the real one's
    for i in 0..all.len() {
        let one = if i == 0 { s.mid(foe) } else { mid(i - 1) };
        let holds = whole(i) && (i == 0 || whole(i - 1)) && shut < 0.3;
        let two = mid(i);
        if holds && dist((one.0, one.1), (two.0, two.1)) < 152.0 {
            hands(fx, one, two);
        }
    }
    for (i, c) in all.iter().enumerate() {
        let at = mid(i);
        let roll = 0.07 * wave(0.5 * b + 0.5 * i as f64);
        if whole(i) {
            let pinched = folded_in(s, it, c, foe, b).map_or(0.0, |f| f.1);
            let wide = lerp(0.2, 1.0, eo(opens)) * (1.0 - 0.85 * shut) * (1.0 - 0.5 * pinched);
            let place = Place::facing((at.0, at.1, at.2 - 20.0 * shut), roll);
            fx.card(Card::paper(foe, place).size(0.95).squash(wide, 1.0 - 0.6 * shut));
            continue;
        }
        let Some(torn) = c.torn else { continue };
        let since = b - torn;
        rips(fx, foe, at, since, i as u32);
        // and the real one feels it
        if let Some(u) = after(since, 0.0, 0.45) {
            let there = s.mid(foe);
            let (p, q) = (
                between(at, there, eo(1.4 * u - 0.4).max(0.0)),
                between(at, there, eo(1.8 * u)),
            );
            fx.trail(&[p, q], 12.0 * (1.0 - u), RED, 0.9);
        }
    }
    dizzy(fx, s.top(foe), 0.5 * b, there(b, 0.2, 2.4, 0.3), PALE);
}

/// Two small paper hands that hold each other half way between two balls.
fn hands(fx: &mut Fx, one: P3, two: P3) {
    let near = between(one, two, 0.5);
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let way = (two.0 - one.0, h * ((two.2 - one.2) - (two.1 - one.1)));
    let long = dmath::hypot(way.0, way.1).max(1.0);
    let d = (way.0 / long, way.1 / long);
    let mut t = Tool::new(Place::facing((near.0, near.1 + 12.0, near.2 + 6.0), 0.0));
    let on = |u: f64, v: f64| (d.0 * u - d.1 * v, d.1 * u + d.0 * v);
    for side in [-1.0, 1.0] {
        t.taper(
            &[on(side * 24.0, -5.0), on(side * 13.0, -8.0), on(side * 3.0, -4.0)],
            7.0,
            8.0,
            PAPER,
        );
    }
    t.oval(on(-2.0, -2.0), 8.0, 7.0, PAPER);
    t.oval(on(3.0, 0.0), 6.5, 6.0, PAPER);
    fx.tool(t);
}

/// Riiip: two halves flutter off to both sides, those of the `i`th copy higher than the ones before.
fn rips(fx: &mut Fx, foe: usize, at: P3, since: f64, i: u32) {
    let Some(u) = after(since, 0.0, 1.9) else { return };
    let (seed, more) = (3 + i, 0.35 * f64::from(i));
    for left in [true, false] {
        let side = if left { -1.0 } else { 1.0 };
        let flutters = wave(1.1 * since + 0.2 * f64::from(seed)) * seg(u, 0.05, 0.3);
        let high = 60.0 + 34.0 * f64::from(i);
        let at = (
            at.0 + side * (12.0 + 58.0 * (1.0 + more) * eo(1.3 * u)) + 14.0 * flutters,
            at.1,
            (at.2 + high * eo(2.0 * u) - (58.0 + high) * ei(u)).max(6.0),
        );
        let place = Place::facing(at, side * (0.3 + 0.9 * u) + 0.4 * flutters);
        fx.card(
            Card::paper(foe, place)
                .size(0.95)
                .torn(left, seed.into())
                .fade(1.0 - seg(u, 0.75, 1.0)),
        );
    }
}

/// The real one: dizzy at first, and red whenever a copy is torn.
pub fn feels_it(it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    let hurt: f64 = it
        .all("rip")
        .map(|t| there(b, t.b + 0.1, t.b + 0.75, 0.12))
        .sum::<f64>()
        .min(1.0);
    let opens = 1.0 - eo(seg(b, 0.0, 0.3));
    Body {
        squash: (1.0 - 0.7 * opens, 1.0),
        roll: 10.0 * there(b, 0.2, 2.4, 0.4) * wave(0.6 * b),
        tint: [1.0 + 0.25 * hurt, 1.0 - 0.72 * hurt, 1.0 - 0.72 * hurt],
        ..Body::SAME
    }
}
