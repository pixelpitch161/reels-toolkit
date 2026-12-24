//! The letter: an envelope of cream paper with somebody round in it, sealed with gold wax and a harp. Its points are
//! `(to its right, down, toward whoever reads it)` from its middle at size 1; it is 116 wide and 88 high.

use crate::fighters::prelude::*;
use crate::fighters::sousaphone::facets::{Cut, Pose, Stone};

pub const PAPER: Stone = Stone([255.0, 246.0, 222.0], [234.0, 216.0, 178.0], [178.0, 152.0, 116.0]);
const FOLD: V3 = [150.0, 122.0, 92.0];
/// Its sealing wax, dark, middle and light.
pub const WAX: [V3; 3] = [[176.0, 104.0, 20.0], [240.0, 176.0, 48.0], [255.0, 230.0, 128.0]];
const WIDE: f64 = 58.0;
const HIGH: f64 = 44.0;
const THICK: f64 = 9.0;
/// How far it bulges.
const BUMP: f64 = 27.0;
/// How big the bite in its corner is.
const BITE: f64 = 36.0;

/// A blob of wax with a harp in it, `r` big, on the page of `at` at height `z`, as marks on the last part of `cut`.
pub fn wax(cut: &mut Cut, at: &Pose, r: f64, z: f64) {
    let blob = |r: f64, z: f64| -> Vec<P3> {
        let corner = |i: usize| {
            let a = -(i as f64) * dmath::TAU / 11.0;
            let r = r * [1.0, 0.86, 1.06, 0.92, 1.1, 0.88, 1.0, 0.94, 1.08, 0.9, 1.02][i];
            (r * dmath::cos(a), r * dmath::sin(a), z)
        };
        (0..11).map(corner).rev().collect()
    };
    let ink = [54.0, 30.0, 18.0];
    cut.patch(at, &blob(r + 3.0, z), ink)
        .patch(at, &blob(r, z), WAX[1])
        .patch(at, &blob(0.74 * r, z), WAX[0])
        .patch(at, &blob(0.66 * r, z), WAX[2]);
    // the harp: its pillar, its curved neck, its body, three strings
    let k = r / 24.0;
    let to = |x: f64, y: f64| (k * x, k * y, z);
    if Cut::seen(at, (0.0, 0.0, 1.0)) {
        for x in [-3.6, 0.6, 4.8] {
            cut.rod(
                at,
                &[to(x, -8.0), to(x, 5.0 - 1.3 * (x + 3.6))],
                1.0 * k,
                1.0 * k,
                WAX[0],
            );
        }
        let line = [
            (-6.0, 11.0),
            (-8.6, -9.0),
            (-5.0, -11.4),
            (0.4, -7.6),
            (5.0, -8.0),
            (9.6, -11.0),
            (-6.0, 11.0),
        ];
        let line: Vec<P3> = line.iter().map(|&(x, y)| to(x, y)).collect();
        cut.rod(at, &line, 2.4 * k, 2.4 * k, ink);
    }
}

/// Draws it at `at`, sorted among the balls at `sorted`: it bulges `full` of the way, and a corner is `bitten` off.
pub fn letter(fx: &mut Fx, at: &Pose, full: f64, bitten: bool, sorted: P3) {
    // its edge, clockwise for whoever reads it, from its upper left corner
    let mut edge = vec![(-WIDE, -HIGH)];
    if bitten {
        // (round marks of teeth)
        for i in 0..=8 {
            let a = dmath::PI - f64::from(i) * dmath::PI / 16.0;
            let r = BITE - if i % 2 == 1 { 7.0 } else { 0.0 };
            edge.push((WIDE + r * dmath::cos(a), -HIGH + r * dmath::sin(a)));
        }
    } else {
        edge.push((WIDE, -HIGH));
    }
    edge.extend([(WIDE, HIGH), (-WIDE, HIGH)]);
    let n = edge.len();
    let (mid, top) = (THICK + 0.8 * BUMP * full, THICK + BUMP * full + 2.0);
    let ring = |k: f64, z: f64| -> Vec<P3> { edge.iter().map(|&(x, y)| (k * x, k * y, z)).collect() };
    let (low, rim, raised) = (ring(1.0, 0.0), ring(1.0, THICK), ring(0.5, mid));
    let mut cut = Cut::new();
    cut.part(5.0);
    for i in 0..n {
        let j = (i + 1) % n;
        cut.face(at, &[low[i], low[j], rim[j], rim[i]], PAPER)
            .face(at, &[rim[i], rim[j], raised[j], raised[i]], PAPER)
            .face(at, &[raised[i], raised[j], (0.0, 0.0, top)], PAPER);
    }
    let back: Vec<P3> = low.iter().rev().copied().collect();
    cut.face(at, &back, PAPER);
    if Cut::seen(at, (0.0, 0.0, 1.0)) {
        for (i, &(x, y)) in edge.iter().enumerate() {
            if bitten && (2..=8).contains(&i) && i != 5 {
                continue;
            }
            cut.rod(
                at,
                &[(x, y, THICK), (0.5 * x, 0.5 * y, mid), (0.0, 0.0, top)],
                2.4,
                2.4,
                FOLD,
            );
        }
        wax(&mut cut, at, 25.0, top + 1.0);
    }
    cut.draw(fx, sorted, None);
}

/// Wax that has just been splashed all over `at`, `r` far.
pub fn splat(fx: &mut Fx, at: P3, r: f64, seed: u32, sorted: P3) {
    if r < 8.0 {
        return;
    }
    let page = Pose::new(at, 0.0, 1.0);
    // (round lobes all the way round)
    let (p, q) = (dmath::TAU * dice(seed, 1), dmath::TAU * dice(seed, 2));
    let blot = |k: f64, z: f64, x: f64| -> Vec<P3> {
        let corner = |i: u32| {
            let a = f64::from(i) * dmath::TAU / 44.0;
            let far = k * r * (0.76 + 0.14 * dmath::cos(6.0 * a + p) + 0.09 * dmath::cos(11.0 * a + q));
            (x + far * dmath::cos(a), x + far * dmath::sin(a), z)
        };
        (0..44).map(corner).collect()
    };
    let mut cut = Cut::new();
    cut.part(5.0);
    let edge = blot(1.0, 0.0, 0.0);
    for i in 0..edge.len() {
        let wedge = [(0.0, 0.0, 0.0), edge[i], edge[(i + 1) % edge.len()]];
        cut.face(&page, &wedge, Stone::plain(WAX[1]));
    }
    cut.patch(&page, &blot(0.74, 0.5, -6.0), WAX[2]);
    // (and drops)
    for i in 0..7u32 {
        let a = (f64::from(i) + 0.7 * dice(seed, 60 + u64::from(i))) * dmath::TAU / 7.0;
        let far = r * (1.04 + 0.22 * dice(seed, 70 + u64::from(i)));
        let (c, big) = (
            (far * dmath::cos(a), far * dmath::sin(a)),
            7.0 + 6.0 * dice(seed, 80 + u64::from(i)),
        );
        let drop = |i: u32| {
            let a = f64::from(i) * dmath::TAU / 9.0;
            (c.0 + big * dmath::cos(a), c.1 + big * dmath::sin(a), 0.0)
        };
        let drop: Vec<P3> = (0..9).map(drop).collect();
        cut.part(4.0).face(&page, &drop, Stone::plain(WAX[1]));
    }
    cut.draw(fx, sorted, None);
}
