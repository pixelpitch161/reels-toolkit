//! What a boat makes of a floor that is no sea: foam, wakes, spray; and what its funnel gives off. All of it hard white shapes with
//! a pale blue under side and one dark line, so it reads on ice and sand and on a dark floor.

use std::f64::consts::FRAC_PI_4;

use bf_core::dmath::{self as dm, TAU};

use super::canvas::{Canvas, P2, Rgb};
use super::fog::cloud;
use super::solid::{KX, KY};

/// Foam: its shadow, its water, its white.
pub(super) const FOAM: [Rgb; 3] = [[60, 140, 164], [168, 226, 234], [255, 255, 255]];
const LINE: Rgb = [16, 60, 80];
const STEAM: [Rgb; 3] = [[150, 170, 180], [214, 226, 230], [255, 255, 255]];
const SOOT: [Rgb; 3] = [[12, 13, 20], [34, 37, 48], [70, 75, 92]];

/// A direction on the picture as it lies on the floor: its unit vector there, and the one square to it, both in pixels a unit.
fn flat(d: P2) -> (P2, P2) {
    let (x, y) = (d.0 / KX, d.1 / KY);
    let l = dm::hypot(x, y).max(1e-9);
    let (x, y) = (x / l, y / l);
    ((x * KX, y * KY), (-y * KX, x * KY))
}

/// A line of foam along `pts`, as thick (in pixels) as the number beside each point.
fn ribbon(cv: &mut Canvas, lines: &[Vec<(P2, f64)>]) {
    let mut own = Canvas::new(cv.x0, cv.y0, cv.w, cv.h);
    for (k, up, col) in [(1.0, 0.0, FOAM[0]), (1.0, 1.2, FOAM[1]), (0.66, 1.9, FOAM[2])] {
        for l in lines {
            for w in l.windows(2) {
                let (a, b) = (w[0], w[1]);
                if a.1.max(b.1) < 0.6 {
                    continue;
                }
                own.rod(
                    (a.0.0, a.0.1 - up),
                    (b.0.0, b.0.1 - up),
                    0.5 * k * a.1,
                    0.5 * k * b.1,
                    col,
                );
            }
        }
    }
    own.outline(LINE);
    cv.stamp(&own);
}

/// The V behind a boat of scale `s`: `path` is where the floor under its ball was on the picture, the newest first, each with its
/// age (0 now, 1 gone) and its speed then (0 to 1). It begins at the stern.
pub(super) fn wake(cv: &mut Canvas, path: &[(P2, f64, f64)], s: f64) {
    /// From the ball to the stern, in pixels.
    const STERN: f64 = 34.0;
    let mut arms: [Vec<(P2, f64)>; 3] = Default::default();
    let mut far = 0.0;
    for i in 1..path.len().saturating_sub(1) {
        let (p, age, speed) = path[i];
        let d = (path[i - 1].0.0 - path[i + 1].0.0, path[i - 1].0.1 - path[i + 1].0.1);
        far += dm::hypot(p.0 - path[i - 1].0.0, p.1 - path[i - 1].0.1);
        if dm::hypot(d.0, d.1) < 0.2 || far < STERN * s {
            continue;
        }
        let (_, side) = flat(d);
        let out = s * (0.40 + 0.42 * age);
        let fade = (1.0 - age).clamp(0.0, 1.0);
        let lump = 1.0 + 0.16 * dm::sin(1.7 * far / 4.0);
        let thick = 8.5 * s * fade * speed.clamp(0.0, 1.0) * lump;
        for (k, arm) in [(-1.0, 0), (1.0, 1)] {
            arms[arm].push(((p.0 + k * out * side.0, p.1 + k * out * side.1), thick));
        }
        // the churned water in the middle, short
        arms[2].push((p, 9.0 * s * (1.0 - 3.2 * age).max(0.0) * speed.clamp(0.0, 1.0)));
    }
    ribbon(cv, &arms);
}

/// The water piled up before the bow of a boat on `at` that points along `th` (the engine's angle), `u` of it (0 to 1). Draw it
/// before the boat.
pub(super) fn bow_wave(cv: &mut Canvas, at: P2, th: f64, s: f64, u: f64) {
    let u = u.clamp(0.0, 1.0);
    if u < 0.05 {
        return;
    }
    let (c, n) = (dm::cos(th + FRAC_PI_4), dm::sin(th + FRAC_PI_4));
    let mut puffs = vec![];
    for i in 0..6 {
        let v = f64::from(i) / 5.0;
        // from the bow back along the hull, farther out the farther back
        let (a, b) = (1.34 - 0.98 * v, 0.24 + 0.46 * dm::sin(1.35 * v) + 0.10 * u * v);
        let r = s * (4.0 + 7.5 * u) * (1.0 - 0.62 * v);
        for side in [-1.0, 1.0] {
            let b = b * side;
            puffs.push((
                (
                    at.0 + s * KX * (a * c - b * n),
                    at.1 + s * (KY * (a * n + b * c) - 2.0 - 4.0 * u * (1.0 - v)),
                ),
                r,
            ));
        }
    }
    cloud(cv, &puffs, FOAM, [1.5, 3.0], LINE);
}

/// One ball of smoke of radius `r` that began `u` of its life ago (0 to 1): it swells out, hangs and goes to pieces.
fn ball_of(cv: &mut Canvas, at: P2, r: f64, u: f64, cols: [Rgb; 3], line: Rgb) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let grown = 0.45 + 0.55 * (u / 0.12).min(1.0) + 0.12 * u;
    let gone = ((u - 0.70) / 0.30).clamp(0.0, 1.0);
    /// Its lumps: across, down, radius.
    const LUMPS: [(f64, f64, f64); 5] = [
        (0.0, -0.32, 0.62),
        (-0.52, 0.16, 0.52),
        (0.52, 0.18, 0.50),
        (0.02, 0.22, 0.56),
        (0.30, -0.46, 0.34),
    ];
    let puffs: Vec<_> = LUMPS
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let away = 1.0 + 0.9 * gone;
            let k = r * grown;
            let small = (1.0 - gone * (0.75 + 0.12 * i as f64)).max(0.0);
            (
                (at.0 + k * l.0 * away, at.1 + k * l.1 * away - 0.5 * r * gone),
                k * l.2 * small,
            )
        })
        .collect();
    cloud(cv, &puffs, cols, [0.14 * r, 0.30 * r], line);
}

/// A white puff from the funnel.
pub(super) fn puff(cv: &mut Canvas, at: P2, r: f64, u: f64) {
    ball_of(cv, at, r, u, STEAM, super::INK);
}

/// Smoke; `black` when the engine strains or coughs.
pub(super) fn smoke(cv: &mut Canvas, at: P2, r: f64, u: f64, black: bool) {
    if black {
        ball_of(cv, at, r, u, SOOT, [120, 128, 148]);
    } else {
        puff(cv, at, r, u);
    }
}

/// Drops flung out from `at`, `u` of their life (0 to 1).
pub(super) fn splash(cv: &mut Canvas, at: P2, u: f64, s: f64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let mut own = Canvas::new(cv.x0, cv.y0, cv.w, cv.h);
    for i in 0..9 {
        let a = TAU * (f64::from(i) + 0.3 * dm::sin(5.0 * f64::from(i))) / 9.0;
        let (out, high) = (
            16.0 + 14.0 * dm::sin(3.7 * f64::from(i)).abs(),
            26.0 + 9.0 * dm::cos(2.3 * f64::from(i)),
        );
        let r = s * 3.0 * (1.0 - u).max(0.0).sqrt();
        let p = (
            at.0 + s * out * (0.35 + u) * dm::cos(a),
            at.1 + s * (0.6 * out * (0.35 + u) * dm::sin(a) - 4.0 * high * u * (1.0 - u)),
        );
        own.disc(p, r, FOAM[1]);
        own.disc((p.0 - 0.4, p.1 - 0.6), 0.65 * r, FOAM[2]);
    }
    own.outline(LINE);
    cv.stamp(&own);
}

/// A line of foam along `pts`, `w` pixels thick in the middle and running out at both ends.
pub(super) fn foam_line(cv: &mut Canvas, pts: &[P2], w: f64) {
    let n = pts.len().max(2) as f64 - 1.0;
    let l = pts
        .iter()
        .enumerate()
        .map(|(i, p)| (*p, w * (0.35 + 0.65 * dm::sin(0.5 * TAU * i as f64 / n))))
        .collect();
    ribbon(cv, &[l]);
}
