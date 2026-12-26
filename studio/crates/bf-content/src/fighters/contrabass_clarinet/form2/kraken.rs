//! The kraken: a coral head that comes up behind the fog, with two yellow eyes that have seen it all, and its arms over the ropes.

use bf_core::dmath::{self as dm, PI};

use super::INK;
use super::canvas::{Canvas, P2, Rgb, mix};
use super::fog::{EYE, lash};

/// Its skin: shade, body, light.
const SKIN: [Rgb; 3] = [[122, 28, 44], [206, 66, 52], [248, 122, 70]];
const DEEP: Rgb = [164, 44, 48];
const CUP: Rgb = [255, 226, 190];
const YELLOW: [Rgb; 2] = [[255, 214, 70], [255, 244, 170]];
/// How far it has to come up, and how big its eyes are.
const TALL: f64 = 128.0;
const EYEBALL: f64 = 21.0;

/// What its pupils are like: a flat bar (bored) or round (it is startled), 1 their usual size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Pupil {
    Bar(f64),
    Round(f64),
}

/// Its head over the far `post`, `rise` 0 (under the fog) to 1; `lids` 0 wide open to 1 shut; `look` where it looks, -1 to 1 each
/// way. It goes on the fog's back canvas, before the pale puffs, and ends where they hide it.
pub(super) fn head(cv: &mut Canvas, post: P2, rise: f64, lids: f64, pupil: Pupil, look: P2) {
    let rise = rise.clamp(0.0, 1.1);
    if rise <= 0.0 {
        return;
    }
    let foot = post.1 - 8.0 + TALL * (1.0 - rise);
    let mut own = Canvas::new(cv.x0, cv.y0, cv.w, cv.h);
    let dome = |kx: f64, ky: f64, dx: f64, dy: f64| -> Vec<P2> {
        (0..=40)
            .map(|i| {
                let a = PI * f64::from(i) / 40.0;
                // a bulging mantle, a little narrower where it goes into the fog
                let w = 95.0 * kx * (1.0 - 0.05 * (1.0 - dm::sin(a)));
                (
                    post.0 + dx + w * dm::cos(a),
                    foot + dy - TALL * ky * dm::pow(dm::sin(a).max(0.0), 0.62),
                )
            })
            .collect()
    };
    own.poly(&dome(1.0, 1.0, 0.0, 0.0), SKIN[0]);
    own.poly(&dome(0.945, 0.97, -2.0, 0.0), DEEP);
    own.poly(&dome(0.90, 0.955, -5.0, -1.0), SKIN[1]);
    // the light on its crown: a flat crescent on the left
    let shine = |x: f64, y: f64| {
        let e = |cx: f64, cy: f64, rx: f64, ry: f64| {
            let (u, v) = ((x - post.0 - cx) / rx, (y - foot + cy) / ry);
            u * u + v * v <= 1.0
        };
        e(-36.0, 84.0, 40.0, 33.0) && !e(-22.0, 72.0, 44.0, 36.0)
    };
    let was = own.clone();
    own.fill(
        &[(post.0 - 80.0, foot - 122.0), (post.0 + 20.0, foot - 40.0)],
        0.0,
        |x, y| (shine(x, y) && was.get(x.floor() as i32, y.floor() as i32) == Some(SKIN[1])).then_some(SKIN[2]),
    );
    // its spots
    for (x, up, r) in [
        (-8.0, 104.0, 5.0),
        (9.0, 111.0, 3.0),
        (38.0, 98.0, 6.5),
        (53.0, 84.0, 3.2),
        (-3.0, 42.0, 3.0),
        (7.0, 34.0, 4.2),
        (24.0, 110.0, 2.2),
    ] {
        own.ellipse((post.0 + x, foot - up), r, 0.72 * r, DEEP);
    }
    let startled = if lids < 0.08 { 1.13 } else { 1.0 };
    for side in [-1.0, 1.0] {
        let c = (post.0 + side * EYE.0, post.1 - EYE.1 + TALL * (1.0 - rise));
        eye(&mut own, c, EYEBALL * startled, lids, pupil, look, side);
    }
    own.outline(INK);
    // what the pale bank does not cover is not drawn
    own.each(|x, y, c| {
        if f64::from(y) < post.1 - 27.0 {
            cv.put(x, y, c);
        }
    });
}

/// One eye. Its heavy lid slopes down to the outside: it is bored, not cross.
fn eye(cv: &mut Canvas, c: P2, r: f64, lids: f64, pupil: Pupil, look: P2, side: f64) {
    let lids = lids.clamp(0.0, 1.0);
    // the ball of the eye stands out of the skin
    cv.ellipse((c.0, c.1 + 1.0), r + 4.0, r + 3.5, SKIN[0]);
    cv.ellipse(c, r + 3.0, r + 2.5, DEEP);
    if lids > 0.96 {
        cv.ellipse(c, r + 1.0, r + 0.5, SKIN[1]);
        lash(cv, (c.0, c.1 + 0.1 * r), 0.86 * r, INK);
        return;
    }
    cv.disc(c, r + 1.5, INK);
    cv.disc(c, r, YELLOW[0]);
    cv.ellipse((c.0 - 0.20 * r, c.1 - 0.22 * r), 0.62 * r, 0.56 * r, YELLOW[1]);
    // the pupil keeps clear of the lid
    let low = 0.42 * lids;
    let p = (
        c.0 + 0.34 * r * look.0.clamp(-1.0, 1.0),
        c.1 + r * (0.32 * look.1.clamp(-1.0, 1.0) * (1.0 - lids) + low),
    );
    match pupil {
        Pupil::Bar(k) => {
            let (w, h) = (0.50 * r * k, 0.20 * r * k);
            cv.rod((p.0 - w, p.1), (p.0 + w, p.1), h, h, INK);
            cv.disc((p.0 - 0.6 * w, p.1 - 0.3 * h), 1.6, [255, 255, 245]);
        }
        Pupil::Round(k) => {
            cv.disc(p, 0.30 * r * k, INK);
            cv.disc((p.0 - 0.10 * r, p.1 - 0.12 * r), 0.09 * r, [255, 255, 245]);
        }
    }
    if lids > 0.01 {
        // the upper lid down to its edge, and a little of the lower one
        let edge = c.1 - r + 2.0 * r * lids;
        let slope = 0.13 * side * (1.0 - lids);
        cv.fill(
            &[(c.0 - r - 2.0, c.1 - r - 2.0), (c.0 + r + 2.0, c.1 + r + 2.0)],
            0.0,
            |x, y| {
                let (dx, dy) = (x - c.0, y - c.1);
                if dx * dx + dy * dy > (r + 1.5) * (r + 1.5) {
                    return None;
                }
                let e = y - (edge + slope * dx);
                if e < -2.0 {
                    // the light on it, a small flat crescent
                    let (u, v) = ((dx + 0.18 * r) / (0.62 * r), (dy + 0.98 * r) / (0.42 * r));
                    Some(if u * u + v * v < 1.0 { SKIN[2] } else { SKIN[1] })
                } else if e < 0.4 {
                    Some(INK)
                } else {
                    (dy > r * (1.0 - 0.34 * lids)).then_some(DEEP)
                }
            },
        );
    }
}

/// A smooth line through its control points (a Bezier of any order), `n` pieces.
fn bend(p: &[P2], n: usize) -> Vec<P2> {
    (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let mut q = p.to_vec();
            while q.len() > 1 {
                q = q
                    .windows(2)
                    .map(|w| (w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t))
                    .collect();
            }
            q[0]
        })
        .collect()
}

/// The line cut into equal steps of `step` pixels.
fn even(p: &[P2], step: f64) -> Vec<P2> {
    let mut out = vec![p[0]];
    let mut left = step;
    for w in p.windows(2) {
        let l = dm::hypot(w[1].0 - w[0].0, w[1].1 - w[0].1);
        let mut at = left;
        while at <= l {
            let t = at / l;
            out.push((w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t));
            at += step;
        }
        left = at - l;
    }
    out
}

/// An arm along `path`, from the half width `w0` to `w1` at its tip; its suckers are on the side `side` of the way it runs (+1
/// its right, -1 its left on the picture).
pub(super) fn arm(cv: &mut Canvas, path: &[P2], w0: f64, w1: f64, side: f64) {
    if path.len() < 2 {
        return;
    }
    let p = even(path, 1.5);
    let n = p.len().max(2) as f64 - 1.0;
    let wide = |i: usize| w0 + (w1 - w0) * dm::pow(i as f64 / n, 1.25);
    let mut own = Canvas::new(cv.x0, cv.y0, cv.w, cv.h);
    for (col, off, k) in [(SKIN[0], 0.0, 1.0), (SKIN[1], -0.10, 0.86), (SKIN[2], -0.44, 0.38)] {
        for (i, q) in p.iter().enumerate() {
            let r = wide(i);
            own.disc((q.0 + 0.6 * off * r, q.1 + off * r), k * r, col);
        }
    }
    let mut far = 0.0;
    for i in 1..p.len() - 1 {
        far += 1.5;
        let r = wide(i);
        if far < 1.25 * r + 2.2 {
            continue;
        }
        far = 0.0;
        let (dx, dy) = (p[i + 1].0 - p[i - 1].0, p[i + 1].1 - p[i - 1].1);
        let l = dm::hypot(dx, dy).max(1e-6);
        let c = (p[i].0 - dy / l * side * 0.56 * r, p[i].1 + dx / l * side * 0.56 * r);
        let cup = (0.34 * r).max(1.5);
        own.disc(c, cup + 0.9, mix(SKIN[0], SKIN[1], 0.4));
        own.disc(c, cup, CUP);
        if cup > 2.6 {
            own.disc((c.0 + 0.3, c.1 + 0.3), 0.46 * cup, SKIN[0]);
        }
    }
    own.outline(INK);
    cv.stamp(&own);
}

/// The line of an arm that comes in over the ropes from the picture's edge on `side` (-1 left, +1 right) and slaps down with its
/// tip at `tip`: `u` 0 it stands up over the ring, 1 it lies flat.
pub(super) fn slapped(side: f64, tip: P2, u: f64) -> Vec<P2> {
    let u = u.clamp(0.0, 1.0);
    let edge = if side < 0.0 { -16.0 } else { 376.0 };
    // it falls faster and faster, its tip last
    let (body, end) = (1.0 - u * u, 1.0 - u * u * u);
    let span = (tip.0 - edge).abs();
    let x = |k: f64| edge - side * span * k;
    bend(
        &[
            (edge, tip.1 + 60.0 - 36.0 * body),
            (x(0.25), tip.1 - 14.0 - 136.0 * body),
            (x(0.52), tip.1 + 66.0 - 214.0 * body),
            (x(0.82 - 0.30 * end), tip.1 + 26.0 - 200.0 * end),
            (x(1.02 - 0.28 * end), tip.1 - 26.0 - 110.0 * end),
            (x(1.0 - 0.10 * end), tip.1 - 72.0 * end),
        ],
        90,
    )
}

/// The strip of floor such an arm will lie on, for the shadow shown before it: a closed line, `w` its half width at the ropes.
pub(super) fn strip(side: f64, tip: P2, w: f64) -> Vec<P2> {
    let line = slapped(side, tip, 1.0);
    let n = line.len() as f64 - 1.0;
    let at = |i: usize, k: f64| {
        let v = i as f64 / n;
        (line[i].0, line[i].1 + k * w * (1.0 - 0.62 * dm::pow(v, 1.25)) + 4.0)
    };
    let mut p: Vec<P2> = (0..line.len()).step_by(4).map(|i| at(i, -1.0)).collect();
    p.extend((0..line.len()).step_by(4).rev().map(|i| at(i, 1.0)));
    p
}

/// The lines of an arm that comes from `from` and has a ball in its grip: the one behind the ball, the one round before it.
pub(super) fn holding(ball: P2, from: P2) -> (Vec<P2>, Vec<P2>) {
    let k = if from.0 <= ball.0 { 1.0 } else { -1.0 };
    let b = |x: f64, y: f64| (ball.0 + k * x, ball.1 + y);
    let lift = (from.1 - ball.1).clamp(-200.0, 260.0);
    let behind = bend(
        &[
            from,
            (from.0 + k * 0.55 * (ball.0 - from.0).abs(), from.1 - 0.18 * lift),
            b(-98.0, 0.30 * lift),
            b(-66.0, -10.0),
            b(-20.0, -18.0),
            b(2.0, -10.0),
        ],
        90,
    );
    let before = bend(
        &[
            b(-42.0, -12.0),
            b(-42.0, 26.0),
            b(-6.0, 48.0),
            b(40.0, 36.0),
            b(50.0, 4.0),
            b(36.0, -12.0),
        ],
        60,
    );
    (behind, before)
}

/// Half as wide as the holding arm is at the picture's edge, at the ball and at its tip.
pub(super) const GRIP: [f64; 3] = [19.0, 12.5, 4.5];

/// Draws the arm that holds a ball: `back` goes behind the ball, `front` over it.
pub(super) fn hold(back: &mut Canvas, front: &mut Canvas, ball: P2, from: P2) {
    let (behind, before) = holding(ball, from);
    let side = if from.0 <= ball.0 { -1.0 } else { 1.0 };
    arm(back, &behind, GRIP[0], GRIP[1], side);
    arm(front, &before, GRIP[1], GRIP[2], side);
}
