//! What the three big moves share: a body between the balls ([`slots`]), the marks things leave on the floor, dust, hearts, petals.

use std::sync::OnceLock;

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::scene::{POST, R_BALL as R, to_world};

use super::act::Scene;
use super::bloom::Flower;
use super::body::Shot;
use super::draw::{BLACK_EDGE, INK, P2, Patch, W2, WHITE, WINE, dim, put, px, rnd, spring, ss};
use super::rose::Cloth;
use super::temper::{DUST, cloud};

/// The bodies of a frame as the camera sees them: looked at once, drawn in several layers.
#[derive(Default)]
pub(super) struct Shots {
    pub(super) bull: OnceLock<Option<Shot>>,
    pub(super) wood: OnceLock<Option<Shot>>,
    pub(super) cloth: OnceLock<Option<Cloth>>,
    pub(super) rose: OnceLock<Option<Flower>>,
}

/// This frame's.
pub(super) fn shots<'a>(s: &Scene<'a>) -> Option<&'a Shots> {
    s.f.memo[s.k]
        .get_or_init(|| Box::new(Shots::default()))
        .downcast_ref::<Shots>()
}

/// A ball a body can stand behind or in front of: how deep its middle is, and how deep the painter has it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Round {
    pub(super) z: f64,
    pub(super) painted: f64,
}

/// The balls that are to be seen, far to near.
pub(super) fn rounds(s: &Scene<'_>) -> Vec<Round> {
    let mut out: Vec<Round> =
        s.f.fs
            .iter()
            .filter(|st| st.vis && st.scale > 0.05)
            .map(|st| Round {
                z: s.cam().depth(&[to_world(st.p[0], st.p[1], R + st.lift)])[0],
                painted: super::Form2::depth(s.cam(), st),
            })
            .collect();
    out.sort_by(|a, b| b.painted.total_cmp(&a.painted));
    out
}

/// In which layer a pixel `z` deep lies: 0 behind every ball, one more for every ball it is in front of.
pub(super) fn slot(balls: &[Round], z: f32) -> usize {
    balls.iter().take_while(|b| f64::from(z) < b.z).count()
}

/// The layers of a body that stands among `balls`: how deep the painter must have each. `own` is how deep the body itself is.
pub(super) fn slots(balls: &[Round], own: f64) -> Vec<f64> {
    // (what a ball wears lies within 0.045 of it)
    const OFF: f64 = 0.06;
    let n = balls.len();
    if n == 0 {
        return vec![own];
    }
    (0..=n)
        .map(|i| match (i.checked_sub(1).map(|j| balls[j].painted), balls.get(i)) {
            (Some(far), Some(near)) if far - near.painted < 2.0 * OFF => (far + near.painted) / 2.0,
            (Some(far), Some(near)) => own.clamp(near.painted + OFF, far - OFF),
            (Some(far), None) => own.min(far - OFF),
            (None, Some(near)) => own.max(near.painted + OFF),
            (None, None) => own,
        })
        .collect()
}

/// A mark on the floor, as strong as `a`: darker, or light on a dark floor.
pub(super) fn mark(arr: &mut Img<f32>, dark: f64, x: i64, y: i64, a: f64) {
    if dark > 0.0 {
        put(arr, x, y, BLACK_EDGE, 0.6 * a * dark);
    }
    if dark < 1.0 {
        dim(arr, x, y, 1.0 - 0.42 * a * (1.0 - dark));
    }
}

/// A burst of dust on the floor at `q`, `age` seconds old, `big` units wide: clouds that roll out all round, or only within `wide`
/// radians of the way `to` (ring frame).
#[allow(clippy::too_many_arguments)]
pub(super) fn dust(s: &Scene<'_>, arr: &mut Img<f32>, q: W2, age: f64, big: f64, n: usize, to: Option<P2>, seed: u64) {
    const LIFE: f64 = 0.55;
    if !(0.0..LIFE).contains(&age) {
        return;
    }
    let u = age / LIFE;
    let far = 1.0 - (1.0 - u) * (1.0 - u);
    let r = 7.5 * big * ss(0.0, 0.15, u) * (1.0 - ss(0.45, 1.0, u));
    for i in 0..n as u64 {
        let v = (i as f64 + 0.7 * rnd(seed, i)) / n as f64;
        let a = match to {
            Some((th, wide)) => th + wide * (2.0 * v - 1.0),
            None => TAU * v,
        };
        let d = big * (0.35 + (0.75 + 0.5 * rnd(seed, 40 + i)) * far);
        let p = px(
            s.cam(),
            [q[0] + d * dmath::cos(a), q[1] + d * dmath::sin(a)],
            0.12 + 0.35 * big * u,
        );
        cloud(arr, p, r * (0.7 + 0.5 * rnd(seed, 80 + i)), seed + i, DUST);
    }
}

const RED: [V3; 4] = [
    [150.0, 16.0, 56.0],
    [226.0, 44.0, 84.0],
    [255.0, 104.0, 128.0],
    [255.0, 226.0, 232.0],
];

/// A heart, `r` pixels to each side of its middle, leaning `tilt` to the right.
pub(super) fn heart(arr: &mut Img<f32>, c: P2, r: f64, tilt: f64) {
    if r < 1.2 {
        return;
    }
    let mut p = Patch::new(c, r * 1.3 + 2.0, r * 1.3 + 2.0);
    let (co, si) = (dmath::cos(tilt), dmath::sin(tilt));
    let at = |x: f64, y: f64| (c.0 + r * (x * co - y * si), c.1 + r * (x * si + y * co));
    let lobe = |p: &mut Patch, k: f64, off: P2, col: V3, on: bool| {
        const N: i32 = 28;
        let pts: Vec<P2> = (0..N)
            .map(|i| {
                let t = f64::from(i) * TAU / f64::from(N);
                let s = dmath::sin(t);
                let x = s * s * s;
                let y = -(13.0 * dmath::cos(t)
                    - 5.0 * dmath::cos(2.0 * t)
                    - 2.0 * dmath::cos(3.0 * t)
                    - dmath::cos(4.0 * t))
                    / 16.0
                    - 0.08;
                at(x * k + off.0, y * k + off.1)
            })
            .collect();
        if on {
            p.fill_on(&pts, col);
        } else {
            p.fill(&pts, col);
        }
    };
    lobe(&mut p, 1.0, (0.0, 0.0), RED[0], false);
    lobe(&mut p, 0.92, (-0.08, -0.07), RED[1], true);
    if r > 5.0 {
        lobe(&mut p, 0.60, (-0.16, -0.16), RED[2], true);
        p.oval_on(at(-0.46, -0.48), 0.17 * r, 0.13 * r, RED[3]);
    } else {
        p.set((c.0 - 0.45 * r) as i64, (c.1 - 0.4 * r) as i64, RED[3]);
    }
    p.inked(arr, None, 1.0);
}

/// A petal that flutters: `n` which one, `age` seconds since it left `from`, thrown `v` pixels a second.
pub(super) fn petal(arr: &mut Img<f32>, from: P2, v: P2, age: f64, n: u64, life: f64) {
    if !(0.0..life).contains(&age) {
        return;
    }
    let drag = 1.0 - dmath::exp(-3.0 * age);
    let sway = 5.0 * dmath::sin(age * 6.0 + n as f64);
    let c = (
        from.0 + v.0 * drag / 3.0 + sway * drag,
        from.1 + v.1 * drag / 3.0 + 34.0 * age * age.min(0.8),
    );
    let th = age * 5.0 + n as f64 * 1.7;
    let thin = 0.35 + 0.65 * dmath::sin(age * 9.0 + n as f64).abs();
    let col = match n % 3 {
        0 => [WINE[4], WINE[3]],
        1 => [WHITE, [206.0, 208.0, 228.0]],
        _ => [[250.0, 206.0, 96.0], [214.0, 150.0, 40.0]],
    };
    let mut p = Patch::new(c, 7.0, 7.0);
    let (co, si) = (dmath::cos(th), dmath::sin(th));
    for i in -3..=3 {
        let f = f64::from(i);
        let w = 1.5 * thin * (1.0 - (f / 4.0) * (f / 4.0)).max(0.0).sqrt();
        p.oval(
            (c.0 + f * co, c.1 + f * si),
            w.max(0.8),
            w.max(0.8),
            col[usize::from(i > 0)],
        );
    }
    p.inked(arr, None, 1.0);
}

/// White strokes that fly out of `c`, `age` seconds after a blow, over `life`: `n` of them from `r` pixels on, within `wide` of `to`.
#[allow(clippy::too_many_arguments)]
pub(super) fn strokes(arr: &mut Img<f32>, c: P2, age: f64, life: f64, r: f64, n: i32, (to, wide): P2, col: V3) {
    let u = age / life;
    if !(0.0..1.0).contains(&u) {
        return;
    }
    for i in 0..n {
        let v = if n > 1 { f64::from(i) / f64::from(n - 1) } else { 0.5 };
        let a = to + wide * (2.0 * v - 1.0);
        let far = r + 16.0 * (1.0 - (1.0 - u) * (1.0 - u));
        let p = super::draw::polar(c, a, far);
        super::temper::stroke(arr, p, a, (9.0 * (1.0 - u)).max(1.0), col);
    }
}

/// A flat ring of ink and white that runs out over the floor round `q`: a thud.
pub(super) fn thud(s: &Scene<'_>, arr: &mut Img<f32>, q: W2, age: f64, big: f64) {
    const LIFE: f64 = 0.32;
    if !(0.0..LIFE).contains(&age) {
        return;
    }
    let u = age / LIFE;
    let r = big * (0.5 + 0.9 * (1.0 - (1.0 - u) * (1.0 - u)));
    let w = 5.0 * (1.0 - u) + 1.0;
    const N: usize = 40;
    let p: Vec<P2> = (0..N)
        .map(|i| {
            let a = i as f64 * TAU / N as f64;
            px(s.cam(), [q[0] + r * dmath::cos(a), q[1] + r * dmath::sin(a)], 0.02)
        })
        .collect();
    for (w, col) in [(w + 2.0, INK), (w, WHITE)] {
        for i in 0..N {
            // (broken, so that it stays a drawing)
            if i % 10 < 7 {
                super::draw::line(arr, p[i], p[(i + 1) % N], w, col, 1.0);
            }
        }
    }
}

/// Up and back down once while `u` goes from 0 to 1.
pub(super) fn hump(u: f64) -> f64 {
    if (0.0..1.0).contains(&u) {
        dmath::sin(u * PI)
    } else {
        0.0
    }
}

/// How far a rope hangs out where something ran into it at `q`, `age` seconds ago and `deep` units at most: adds to `disp`
/// ([`super::act::Act::rope_give`]).
pub(super) fn rope_bump(q: W2, age: f64, deep: f64, side: usize, y: f64, u: &[f64], disp: &mut [f64]) {
    if !(-0.10..1.4).contains(&age) {
        return;
    }
    const REACH: f64 = 1.9;
    let (on, along) = match side {
        0 => (q[1] > REACH, (q[0] + POST) / (2.0 * POST)),
        1 => (q[0] > REACH, (POST - q[1]) / (2.0 * POST)),
        2 => (q[1] < -REACH, (POST - q[0]) / (2.0 * POST)),
        _ => (q[0] < -REACH, (q[1] + POST) / (2.0 * POST)),
    };
    if !on {
        return;
    }
    let k = if age < 0.0 {
        1.0 + age / 0.10
    } else {
        spring(age, 3.4, 4.5)
    };
    let deep = deep * k * (1.0 - (y - 0.8).abs() * 0.35);
    for (d, &v) in disp.iter_mut().zip(u) {
        let k = (v - along) / 0.17;
        *d += deep * dmath::exp(-k * k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_is_drawn_between_the_balls_it_stands_between() {
        let ball = |z: f64| Round { z, painted: z };
        let balls = [ball(20.0), ball(17.0)];
        // behind both, between them, before both: far to near, each layer on its own side of every ball
        for own in [25.0, 18.5, 12.0, 20.0, 17.01] {
            let l = slots(&balls, own);
            assert_eq!(l.len(), 3);
            assert!(
                l[0] > 20.0 && (17.0..20.0).contains(&l[1]) && l[2] < 17.0,
                "{own}: {l:?}"
            );
        }
        assert_eq!(slots(&[], 18.0), [18.0]);
        // two balls as deep as each other leave no room, but nothing breaks
        assert_eq!(slots(&[ball(17.0), ball(17.0)], 17.0)[1], 17.0);
    }
}
