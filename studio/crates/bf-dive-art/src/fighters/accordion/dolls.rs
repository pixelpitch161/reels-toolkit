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
    // snip, snip
    let comes = eo(seg(b, -1.45, -1.05)) * (1.0 - ei(seg(b, -0.3, 0.0)));
    if comes > 0.0 {
        let near = SNIPS
            .iter()
            .map(|&z| eo(seg(b, z - 0.3, z - 0.02)) * (1.0 - eo(seg(b, z + 0.06, z + 0.26))))
            .sum::<f64>();
        let second = eo(seg(b, SNIPS[0] + 0.1, SNIPS[1] - 0.1));
        let at = (
            mid.0 + lerp(230.0, 34.0, comes),
            mid.1 + 4.0,
            mid.2 + lerp(20.0, -24.0, second) + 40.0 * (1.0 - comes),
        );
        scissors(fx, s, at, 1.0 - near.min(1.0));
    }
    for (i, z) in (0_u64..).zip(SNIPS) {
        fx.chips(
            up((mid.0 + 14.0, mid.1), 50.0),
            None,
            age(z),
            0.8,
            9,
            230.0,
            PAPER,
            30 + i,
        );
    }
    fx.blow(mid, None, PALE, 0.7, b * s.beat, 6);
}

/// A great pair of scissors whose blades point to the left, `open` 0 to 1.
fn scissors(fx: &mut Fx, s: &Scene, at: P3, open: f64) {
    let _ = s;
    let mut t = Tool::new(Place::facing(at, 0.0));
    let a = 0.05 + 0.42 * open;
    for v in [-1.0, 1.0] {
        let on = |(x, y): (f64, f64)| {
            let (c, n) = (dmath::cos(a * v), dmath::sin(a * v));
            (x * c - y * n + 34.0, x * n + y * c)
        };
        // a blade, and across the pivot its handle
        t.slab(
            &[(8.0, -6.0), (-66.0, -1.0 * v), (-58.0, 3.5 * v), (8.0, 6.0)].map(on),
            STEEL,
        )
        .metal();
        t.taper(&[(4.0, 0.0), (26.0, 3.0 * v)].map(on), 9.0, 8.0, MAGENTA);
        let ring: Vec<(f64, f64)> = (0..=12)
            .map(|i| polar((42.0, 6.0 * v), dmath::TAU * f64::from(i) / 12.0, 15.0))
            .map(on)
            .collect();
        t.taper(&ring, 8.0, 8.0, MAGENTA);
    }
    t.dot((34.0, 0.0), 4.5, CHROME);
    fx.tool(t);
}

/// Where the copies stand, in their order, and when each is torn.
fn copies(it: &Stay) -> Vec<(Sq, Option<f64>)> {
    let torn = |q: Sq| it.all("rip").find(|t| t.sq.contains(&q)).map(|t| t.b);
    it.came.sq.iter().skip(1).map(|&q| (q, torn(q))).collect()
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
        let to = s.at(all[i].0);
        let (x, y) = (lerp(was.0, to.0, k), lerp(was.1, to.1, k));
        let h = 43.0 + 26.0 * bump(opens) + 2.0 * wave(0.5 * b + 0.33 * i as f64);
        (x, y, h)
    };
    let whole = |i: usize| all[i].1.is_none_or(|t| b < t) && shut < 1.0;
    // their hands: each holds the next one's, and the first one the real one's
    for i in 0..all.len() {
        let one = if i == 0 { s.mid(foe) } else { mid(i - 1) };
        let holds = whole(i) && (i == 0 || whole(i - 1)) && shut < 0.3;
        let two = mid(i);
        if holds && dist((one.0, one.1), (two.0, two.1)) < 152.0 {
            hands(fx, s, one, two);
        }
    }
    for (i, &(_, torn)) in all.iter().enumerate() {
        let at = mid(i);
        let roll = 0.07 * wave(0.5 * b + 0.5 * i as f64);
        if whole(i) {
            let wide = lerp(0.2, 1.0, eo(opens)) * (1.0 - 0.85 * shut);
            let place = Place::facing((at.0, at.1, at.2 - 20.0 * shut), roll);
            fx.card(Card::paper(foe, place).size(0.95).squash(wide, 1.0 - 0.6 * shut));
            continue;
        }
        let Some(torn) = torn else { continue };
        let since = b - torn;
        rips(fx, foe, at, since, 3 + i as u32);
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
fn hands(fx: &mut Fx, s: &Scene, one: P3, two: P3) {
    let (near, size) = (between(one, two, 0.5), 1.0);
    let _ = s;
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let way = (two.0 - one.0, h * ((two.2 - one.2) - (two.1 - one.1)));
    let long = dmath::hypot(way.0, way.1).max(1.0);
    let d = (way.0 / long, way.1 / long);
    let mut t = Tool::sized(Place::facing((near.0, near.1 + 12.0, near.2 + 6.0), 0.0), size);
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

/// Riiip: two halves flutter off to both sides.
fn rips(fx: &mut Fx, foe: usize, at: P3, since: f64, seed: u32) {
    let Some(u) = after(since, 0.0, 1.9) else { return };
    for left in [true, false] {
        let side = if left { -1.0 } else { 1.0 };
        let flutters = wave(1.1 * since + 0.2 * f64::from(seed)) * seg(u, 0.05, 0.3);
        let at = (
            at.0 + side * (12.0 + 58.0 * eo(1.3 * u)) + 14.0 * flutters,
            at.1,
            (at.2 + 60.0 * eo(2.0 * u) - 118.0 * ei(u)).max(6.0),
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
