//! The orca, cut like a crystal: what is seen of it out of the floor, its fin alone, and its tail as it says goodbye. Every
//! point of it is `(ahead, right, up)` from its middle, at size 1: from there to its nose it is 146 long, and 72 wide on each
//! side.

use crate::fighters::prelude::*;
use crate::fighters::sousaphone::facets::{Cut, Pose, Stone};

const BLACK: Stone = Stone([92.0, 104.0, 142.0], [46.0, 52.0, 80.0], [24.0, 27.0, 46.0]);
const WHITE: Stone = Stone([255.0, 255.0, 255.0], [228.0, 237.0, 250.0], [164.0, 182.0, 214.0]);
const SADDLE: Stone = Stone([168.0, 180.0, 210.0], [122.0, 134.0, 168.0], [84.0, 94.0, 128.0]);
const EYE: V3 = [14.0, 12.0, 22.0];
const SHINE: V3 = [255.0, 255.0, 255.0];
const MOUTH: V3 = [112.0, 26.0, 46.0];
const TONGUE: V3 = [232.0, 112.0, 122.0];

const BODY: [(P3, f64, f64); 10] = [
    ((-190.0, 0.0, 0.0), 12.0, 16.0),
    ((-150.0, 0.0, 0.0), 26.0, 32.0),
    ((-105.0, 0.0, 0.0), 44.0, 48.0),
    ((-55.0, 0.0, 0.0), 58.0, 60.0),
    ((-5.0, 0.0, 0.0), 64.0, 64.0),
    ((42.0, 0.0, 0.0), 62.0, 60.0),
    ((82.0, 0.0, 0.0), 53.0, 50.0),
    ((114.0, 0.0, 0.0), 40.0, 37.0),
    ((138.0, 0.0, 0.0), 25.0, 23.0),
    ((150.0, 0.0, 0.0), 12.0, 11.0),
];

/// The orca at `at`, that looks ahead; its mouth is open `jaw` of the way, its side fins are `flap` lifted.
pub fn orca(fx: &mut Fx, at: &Pose, jaw: f64, flap: f64, sorted: P3, floor: Option<f64>) {
    let mut cut = Cut::new();
    // the fin on its back
    let fin = at.from((-8.0, 0.0, 60.0));
    blade(&mut cut, &fin, 0.86, 5.0);
    // its side fins: big round paddles
    for side in [-1.0, 1.0] {
        let root = at.from((44.0, 62.0 * side, -22.0));
        let to = |x: f64, y: f64| (x, y * side, -0.55 * y + 1.1 * flap * y);
        let paddle = [
            to(12.0, -6.0),
            to(14.0, 24.0),
            to(-2.0, 54.0),
            to(-26.0, 66.0),
            to(-44.0, 56.0),
            to(-40.0, 26.0),
            to(-22.0, -6.0),
        ];
        cut.part(6.0).sheet(&root, &paddle, BLACK);
    }
    // its lower jaw
    if jaw > 0.04 {
        let low = at.from((74.0, 0.0, -24.0)).nosed(-0.7 * jaw);
        let ring = [
            ((-6.0, 0.0, -10.0), 40.0, 16.0),
            ((26.0, 0.0, -6.0), 34.0, 13.0),
            ((50.0, 0.0, -1.0), 21.0, 9.0),
            ((62.0, 0.0, 1.0), 9.0, 5.0),
        ];
        cut.part(6.0).loft(&low, &ring, 8, |_, up, _| match up {
            u if u > 0.2 => Stone::plain(TONGUE),
            _ => WHITE,
        });
        for i in 0..4 {
            let x = 14.0 + 12.0 * f64::from(i);
            for side in [-1.0, 1.0] {
                let y = side * (33.0 - 5.6 * f64::from(i));
                let tooth = [(x - 5.0, y, 2.0), (x + 1.0, y, 16.0), (x + 6.0, y, 2.0)];
                cut.sheet(&low, &tooth, Stone::plain(SHINE));
            }
        }
    }
    // its body: black, a white belly and chin
    cut.part(7.0).loft(at, &BODY, 14, |i, up, _| match i {
        0..=1 if up < -0.8 => WHITE,
        2..=5 if up < -0.45 => WHITE,
        6.. if up < -0.12 => WHITE,
        _ => BLACK,
    });
    for side in [-1.0, 1.0] {
        let on = |x: f64, u: f64| {
            let i = (1..BODY.len() - 1).rev().find(|&i| BODY[i].0.0 <= x).unwrap_or(1);
            let ((p, w0, h0), (q, w1, h1)) = (BODY[i], BODY[i + 1]);
            let k = (x - p.0) / (q.0 - p.0);
            let (w, h) = (lerp(w0, w1, k), lerp(h0, h1, k));
            (x, side * w * dmath::cos(u), h * dmath::sin(u))
        };
        // (from the other side its corners go round the other way)
        let turned = |mut pts: Vec<P3>| {
            if side > 0.0 {
                pts.reverse();
            }
            pts
        };
        let round = |c: (f64, f64), r: (f64, f64), tilt: f64| {
            let go = |i: usize| {
                let a = i as f64 * dmath::TAU / 10.0;
                let (x, u) = (r.0 * dmath::cos(a), r.1 * dmath::sin(a));
                on(c.0 + x, c.1 + u + tilt * x)
            };
            turned((0..10).map(go).collect())
        };
        // the white patch behind its eye, the eye, and the grey saddle behind the fin
        cut.patch(at, &round((74.0, 0.42), (27.0, 0.27), 0.004), WHITE.0);
        let eye = on(108.0, 0.14);
        cut.dot(at, eye, (0.2, side, 0.1), 7.5, EYE);
        cut.dot(at, moved(eye, (2.0, 0.0, 2.6)), (0.2, side, 0.1), 2.8, SHINE);
        cut.patch(at, &round((-62.0, 1.12), (22.0, 0.34), 0.0), SADDLE.1);
        if jaw > 0.04 {
            let lip = [
                (84.0, -0.24),
                (112.0, -0.2),
                (138.0, -0.26),
                (138.0, -0.9),
                (112.0, -0.9),
                (84.0, -0.6),
            ];
            cut.patch(at, &turned(lip.iter().map(|&(x, u)| on(x, u)).collect()), MOUTH);
            for i in 0..4 {
                let x = 92.0 + 12.0 * f64::from(i);
                let tooth = vec![
                    on(x + 6.0, -0.23),
                    on(x - 5.0, -0.23),
                    moved(on(x, -0.26), (0.0, 0.0, -14.0)),
                ];
                cut.patch(at, &turned(tooth), SHINE);
            }
        } else if Cut::seen(at, (0.0, side, 0.0)) {
            cut.rod(at, &[on(80.0, -0.2), on(112.0, -0.16), on(140.0, -0.2)], 2.4, 2.4, EYE);
        }
    }
    cut.draw(fx, sorted, floor);
}

/// The tall fin, `size` big, as a part of `cut`: 122 high at size 1, its foot 72 long.
fn blade(cut: &mut Cut, at: &Pose, size: f64, line: f64) {
    let at = at.sized(size);
    let front = [(40.0, 0.0, -6.0), (24.0, 0.0, 48.0), (-2.0, 0.0, 92.0)];
    let back = [(-36.0, 0.0, -6.0), (-19.0, 0.0, 40.0), (-22.0, 0.0, 84.0)];
    let tip = (-34.0, 0.0, 124.0);
    cut.part(line);
    for side in [-1.0, 1.0] {
        let ridge = [
            (-2.0, 11.0 * side, -6.0),
            (0.0, 7.0 * side, 44.0),
            (-12.0, 4.0 * side, 88.0),
        ];
        let mut face = |pts: &[P3]| {
            // (from the other side they go round the other way)
            let pts: Vec<P3> = if side > 0.0 {
                pts.to_vec()
            } else {
                pts.iter().rev().copied().collect()
            };
            cut.face(&at, &pts, BLACK);
        };
        for i in 0..2 {
            face(&[front[i], ridge[i], ridge[i + 1], front[i + 1]]);
            face(&[ridge[i], back[i], back[i + 1], ridge[i + 1]]);
        }
        face(&[front[2], ridge[2], tip]);
        face(&[ridge[2], back[2], tip]);
    }
}

/// Its fin alone, looking ahead, standing in the floor.
pub fn fin(fx: &mut Fx, at: &Pose, sorted: P3, floor: Option<f64>) {
    let mut cut = Cut::new();
    blade(&mut cut, at, 1.0, 5.5);
    cut.draw(fx, sorted, floor);
}

/// Its tail, straight up, 100 high and 150 wide, seen from the side that `at` looks to; it `waves`.
pub fn tail(fx: &mut Fx, at: &Pose, waves: f64, sorted: P3, floor: Option<f64>) {
    let mut cut = Cut::new();
    let stem = [
        ((0.0, 0.0, -90.0), 40.0, 44.0),
        ((0.0, 0.0, -30.0), 26.0, 32.0),
        ((0.0, 0.0, 30.0), 15.0, 20.0),
        ((0.0, 0.0, 66.0), 11.0, 12.0),
    ];
    cut.part(6.0).loft(at, &stem, 10, |_, _, _| BLACK);
    let end = at.from((0.0, 0.0, 60.0)).nosed(0.7 * waves);
    for side in [-1.0, 1.0] {
        let p = |y: f64, z: f64, x: f64| (x, y * side, z);
        let fluke = [
            p(0.0, 2.0, 0.0),
            p(30.0, 10.0, 6.0),
            p(62.0, 36.0, 12.0),
            p(76.0, 50.0, 12.0),
            p(48.0, 52.0, 10.0),
            p(20.0, 44.0, 6.0),
            p(0.0, 32.0, 0.0),
        ];
        cut.part(6.0).sheet(&end, &fluke, BLACK);
        cut.nearer(12.0);
    }
    cut.draw(fx, sorted, floor);
}

const ICE: Stone = Stone([255.0, 255.0, 255.0], [196.0, 228.0, 250.0], [112.0, 164.0, 214.0]);

/// Splinters of the floor's ice that stand up all round `at`, `r` away, as something bursts out there: `k` of the way up.
pub fn crown(fx: &mut Fx, s: &Scene, at: (f64, f64), r: f64, k: f64, seed: u32) {
    if k < 0.03 {
        return;
    }
    for i in 0..11u32 {
        let d = |n: u64| dice(seed + 17 * i, n);
        let way = (f64::from(i) + 0.5 * d(1)) * dmath::TAU / 11.0;
        let foot = polar(at, way, r + 10.0 * d(2));
        if !s.geo.holds(foot) {
            continue;
        }
        let pose = Pose::new(up(foot, 0.0), way, k);
        let wide = 15.0 + 8.0 * d(3);
        let tip = (26.0 + 22.0 * d(5), 8.0 * (d(6) - 0.5), 52.0 + 44.0 * d(4));
        let (left, right, out) = ((-6.0, -wide, 0.0), (-6.0, wide, 0.0), (15.0, 0.0, 0.0));
        let mut cut = Cut::new();
        cut.part(4.0)
            .sheet(&pose, &[left, right, tip], ICE)
            .sheet(&pose, &[right, out, tip], ICE)
            .sheet(&pose, &[out, left, tip], ICE);
        cut.draw(fx, up(foot, 0.0), None);
    }
}
