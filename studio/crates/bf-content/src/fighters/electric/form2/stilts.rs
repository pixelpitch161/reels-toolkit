//! TAPPING, with both hands, which here are feet: up on two legs of folded lightning, a step on every beat, and the Electric
//! never looks where it treads. Then the two feet are a fence, there is a beat of nothing, and it sits down.

use bf_core::dmath::{self, PI};
use bf_core::thunder::legs;
use bf_picture::scene::R_BALL as R;

use super::art::{Heat, bolt, fern, floor_cracks, scorch};
use super::ink::{Dice, Mask, P2, PALE, Pen, lerp, spring, ss};
use super::scene::{Ball, Scene};
use super::story::{Stilts, does};
use super::wait::thud;

/// How much higher than the fight has it the ball is drawn at its highest (pixels).
const MORE: f64 = 62.0;
/// The highest the middle of the ball may be on the picture, so that the headstock stays on it.
const CEILING: f64 = 104.0;
/// How high somebody sits on a flat enemy, beyond what the fight says (pixels).
const CUSHION: f64 = 25.0;
/// How flat that enemy is.
const FLATTENED: f64 = 0.6;

/// How long its legs are, as a share of their longest.
fn tall(q: &Stilts, s: &Scene<'_>, b: f64) -> f64 {
    if q.sit.is_some_and(|x| s.t >= x.0) {
        0.0
    } else {
        legs::tall(b)
    }
}

/// The Electric's ball: up there.
pub(super) fn me(s: &Scene<'_>, mut ball: Ball) -> Ball {
    let Some((q, b)) = s.st.legs(s.t) else { return ball };
    let up = tall(q, s, b);
    // (at the back of the ring there is less room above it)
    let room = s.px(s.me, R + ball.lift).1 - ball.off.1 - CEILING;
    ball.off.1 += (MORE * up).min(room);
    // the body sinks a little into every step
    if let Some(w) = q.swings.iter().rev().find(|w| w.t1 <= s.t) {
        ball.off.1 -= 6.0 * spring(s.t - w.t1, 4.0, 9.0) * up;
    }
    if let Some((t, _, on_foe)) = q.sit {
        let age = s.t - t;
        if age >= 0.0 {
            let up = ss(legs::UP, legs::END, b);
            if on_foe {
                ball.off.1 += CUSHION * (1.0 - up);
            }
            ball.off.1 -= 4.0 * spring(age, 4.5, 7.0);
        }
    }
    ball.near = ball.near.max(0.8);
    ball
}

/// The enemy's: it shakes in the fence, and is a cushion.
pub(super) fn foe(s: &Scene<'_>, mut ball: Ball) -> Ball {
    let Some((q, b)) = s.st.legs(s.t) else { return ball };
    match s.st.pose(s.t).does {
        does::BETWEEN => {
            ball.off.0 += if s.tick().is_multiple_of(2) { 1.5 } else { -1.5 };
        }
        does::SAT_ON => {
            let age = q.sit.map_or(0.0, |x| s.t - x.0);
            let back = ss(legs::UP - 0.1, legs::UP + 0.25, b);
            let sy = lerp(FLATTENED + 0.12 * spring(age, 4.5, 7.0), 1.0, back);
            ball.sy = sy;
            ball.sx = 1.0 + 0.6 * (1.0 - sy);
            ball.off.1 -= 20.0 * (1.0 - sy);
        }
        _ => {}
    }
    ball
}

/// Its hips and feet on the picture, and which way each knee points; none while it has no legs.
fn limbs(s: &Scene<'_>) -> Option<[(P2, P2, f64, f64); 2]> {
    let (q, b) = s.st.legs(s.t)?;
    let c = s.me_px();
    let up = tall(q, s, b);
    if let Some((t, ..)) = q.sit.filter(|x| s.t >= x.0) {
        // it dangles them, and taps on, bored
        let gone = ss(legs::UP - 0.2, legs::UP + 0.1, b);
        if gone >= 1.0 {
            return None;
        }
        let beats = s.st.b(s.t, t);
        return Some([0, 1].map(|i| {
            let side = if i == 1 { 1.0 } else { -1.0 };
            let kick = (dmath::sin(PI * (2.0 * beats + i as f64))).max(0.0);
            let hip = (c.0 + side * 9.0, c.1 + 19.0);
            let foot = (c.0 + side * (17.0 + 7.0 * kick), c.1 + 43.0 - 6.0 * kick);
            (hip, super::ink::lerp_p(foot, hip, gone), side, 0.62)
        }));
    }
    if up <= 0.02 {
        return None;
    }
    let feet = q.feet_at(s.t);
    let low = (c.0, c.1 + 20.0);
    Some([0, 1].map(|i| {
        let side = if i == 1 { 1.0 } else { -1.0 };
        let (at, step) = feet[i];
        let f = s.px(at, 0.0);
        let hip = (c.0 + side * 13.0, c.1 + 20.0);
        // (they grow down from under the ball)
        let grown = ss(legs::RISES - 0.1, legs::RISES + 0.4, b);
        let foot = (lerp(low.0, f.0, grown), lerp(low.1, f.1 - 26.0 * step, grown));
        (hip, foot, side, 1.0)
    }))
}

/// How deep each leg stands.
pub(super) fn deep(s: &Scene<'_>) -> [Option<f64>; 2] {
    let (Some(_), Some((q, _))) = (limbs(s), s.st.legs(s.t)) else {
        return [None; 2];
    };
    let mine = s.ball_deep(s.k);
    if q.sit.is_some_and(|x| s.t >= x.0) {
        return [Some(mine + 0.01); 2];
    }
    q.feet_at(s.t).map(|(at, _)| Some(s.deep(at, 0.1).max(mine + 0.03)))
}

/// One leg: thigh out to the knee, shin back in, a last short fold into the spike.
pub(super) fn leg(s: &Scene<'_>, pen: &mut Pen<'_>, i: usize) {
    let Some(l) = limbs(s) else { return };
    let (h, f, side, k) = l[i];
    let (dx, dy) = (f.0 - h.0, f.1 - h.1);
    let long = dmath::hypot(dx, dy);
    if long < 8.0 {
        return;
    }
    let bent = (long / 105.0).clamp(0.25, 1.25);
    let knee = 30.0 * bent;
    let p = [
        h,
        (h.0 + dx * 0.38 + side * knee, h.1 + dy * 0.40),
        (h.0 + dx * 0.70 - side * knee * 0.22, h.1 + dy * 0.60),
        f,
    ];
    let w = [15.0, 17.0, 15.0, 6.0].map(|w| w * k * (0.55 + 0.45 * bent).min(1.0));
    bolt(pen, &p, &w, &[], usize::from(i == 1));
}

/// Where it trod, and where it will tread.
pub(super) fn floor(s: &Scene<'_>, pen: &mut Pen<'_>) {
    for q in s.st.stilts.iter().filter(|q| q.t0 <= s.t) {
        let b = s.st.b(s.t, q.t0);
        if b > legs::END + 10.0 {
            continue;
        }
        let live = s.t < q.end;
        for (n, w) in q.swings.iter().enumerate() {
            let c = s.px(w.to, 0.0);
            let seed = 60 + n as u64 * 7 + q.t0 as u64;
            let age = s.st.b(s.t, w.t1);
            if age < 0.0 {
                // the next step is written on the floor first
                let u = ss(-1.0, -0.35, age);
                if u > 0.0 && live {
                    floor_cracks(pen, c, 30.0 * u, seed);
                }
                continue;
            }
            if w.t1 > q.end {
                continue;
            }
            let fade = 1.0 - ss(7.0, 10.0, age);
            if fade <= 0.0 {
                continue;
            }
            pen.a = fade;
            scorch(pen, c, &fern(seed, 30.0, 7, 7.0), Heat::after(age), ss(0.0, 0.25, age));
            pen.a = 1.0;
        }
        if let Some((t, p, _)) = q.sit {
            let age = s.st.b(s.t, t);
            if (0.0..10.0).contains(&age) {
                pen.a = 1.0 - ss(7.0, 10.0, age);
                floor_cracks(pen, s.px(p, 0.0), 66.0 * ss(0.0, 0.2, age).max(0.4), 90 + q.t0 as u64);
                pen.a = 1.0;
            }
        }
    }
}

/// Chips where a foot goes in, dust where it sits down, and the enemy sweats.
pub(super) fn over(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some(q) = s.st.stilts.iter().rev().find(|q| q.t0 <= s.t) else {
        return;
    };
    for (n, w) in q.swings.iter().enumerate() {
        let age = s.t - w.t1;
        if !(0.0..0.35).contains(&age) || w.t1 > q.end {
            continue;
        }
        let c = s.px(w.to, 0.0);
        if w.hit {
            thud(pen, (c.0, c.1 - 6.0), age, 0.9, n as u64 + 11);
        }
        let mut d = Dice::new(n as u64 * 31 + 5);
        for i in 0..5 {
            let a = d.from(-2.8, -0.3);
            let v = d.from(60.0, 130.0);
            let o = (
                c.0 + dmath::cos(a) * v * age,
                c.1 + dmath::sin(a) * v * age + 260.0 * age * age,
            );
            let r = d.from(2.0, 3.6) * (1.0 - age / 0.42);
            let m = Mask::poly(&[(o.0 - r, o.1), (o.0, o.1 - r), (o.0 + r, o.1 + 0.4 * r), (o.0, o.1 + r)]);
            pen.ink(&m, 1);
            pen.put(&m, if i % 2 == 0 { PALE } else { [172.0, 162.0, 204.0] });
        }
    }
    if let Some((t, p, on_foe)) = q.sit {
        let age = s.t - t;
        let c = s.px(p, 0.0);
        if (0.0..0.5).contains(&age) {
            // a flat ring of canvas dust, pushed out by a seat
            let u = age / 0.5;
            let far = 34.0 + 46.0 * (1.0 - (1.0 - u) * (1.0 - u));
            let mut d = Dice::new(17);
            for i in 0..11 {
                let a = PI * 2.0 * f64::from(i) / 11.0 + d.from(-0.2, 0.2);
                let r = d.from(5.0, 9.0) * (1.0 - u);
                if r < 1.0 {
                    continue;
                }
                let o = (
                    c.0 + dmath::cos(a) * far,
                    c.1 + 4.0 + dmath::sin(a) * far * 0.6 - 6.0 * u,
                );
                let m = Mask::ell(o, r, 0.72 * r);
                pen.ink(&m, 1);
                pen.put(&m, [226.0, 220.0, 240.0]);
                pen.put(&m.rim(-1, -1), [172.0, 162.0, 204.0]);
            }
            if on_foe {
                thud(pen, (c.0, c.1 + 4.0), age, 1.5, 23);
            }
        }
    }
    if s.st.pose(s.t).does == does::BETWEEN {
        sweat(s, pen);
    }
}

/// Drops off the enemy between its feet.
fn sweat(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let c = s.foe_px();
    let t = s.t * 2.6;
    for i in 0..4 {
        let u = (t + i as f64 * 0.27).rem_euclid(1.0);
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let o = (
            c.0 + side * (31.0 + 12.0 * u),
            c.1 - 22.0 + 7.0 * f64::from(i / 2) - 12.0 * u + 26.0 * u * u,
        );
        let m = Mask::poly(&[
            (o.0, o.1 - 5.0),
            (o.0 + 3.0, o.1 + 1.0),
            (o.0, o.1 + 4.0),
            (o.0 - 3.0, o.1 + 1.0),
        ]);
        pen.ink(&m, 1);
        pen.put(&m, [120.0, 200.0, 255.0]);
        pen.put(&m.rim(1, 1), [220.0, 244.0, 255.0]);
    }
}

/// Its own shadow far below, small and dark.
pub(super) fn shadow(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some((q, b)) = s.st.legs(s.t) else { return };
    let up = tall(q, s, b);
    if up > 0.3 {
        let c = s.px(s.me, 0.0);
        pen.shadow((c.0 + 4.0, c.1), 30.0 * up, 11.0 * up, 0.62);
    }
}
