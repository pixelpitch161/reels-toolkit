//! The orca, cut like a crystal: what is seen of it out of the floor, its fin alone, and its tail as it says goodbye. Every
//! point of it is `(ahead, right, up)` from its middle, at size 1: from there to its nose it is 153 long, and 45 wide on each
//! side.

use crate::fighters::prelude::*;
use crate::fighters::sousaphone::facets::{Cut, Pose, Stone};

const BLACK: Stone = Stone([72.0, 82.0, 116.0], [34.0, 38.0, 60.0], [18.0, 20.0, 36.0]);
const WHITE: Stone = Stone([255.0, 255.0, 255.0], [228.0, 237.0, 250.0], [164.0, 182.0, 214.0]);
/// The light and the dark half of its side fins.
const LIT: Stone = Stone::plain([70.0, 80.0, 114.0]);
const SHADE: Stone = Stone::plain([34.0, 38.0, 60.0]);
const EYE: V3 = [14.0, 12.0, 22.0];
const SHINE: V3 = [255.0, 255.0, 255.0];
const MOUTH: V3 = [112.0, 26.0, 46.0];
const TONGUE: V3 = [232.0, 112.0, 122.0];

/// Its middle line from its tail to its nose, bent like a bow, and half its width and height there.
const BODY: [(P3, f64, f64); 12] = [
    ((-196.0, 0.0, -26.0), 12.0, 14.0),
    ((-160.0, 0.0, -12.0), 22.0, 25.0),
    ((-116.0, 0.0, 1.0), 33.0, 37.0),
    ((-70.0, 0.0, 9.0), 41.0, 46.0),
    ((-22.0, 0.0, 13.0), 45.0, 50.0),
    ((22.0, 0.0, 12.0), 44.0, 48.0),
    ((58.0, 0.0, 9.0), 40.0, 42.0),
    ((88.0, 0.0, 4.0), 33.0, 34.0),
    ((114.0, 0.0, -2.0), 25.0, 25.0),
    ((134.0, 0.0, -8.0), 17.0, 16.0),
    ((147.0, 0.0, -12.0), 10.0, 9.0),
    ((153.0, 0.0, -14.0), 4.0, 4.0),
];
/// The tip of its nose.
pub const NOSE: P3 = (153.0, 0.0, -14.0);
/// Where its jaws meet.
const HINGE: P3 = (84.0, 0.0, -14.0);

/// The orca at `at`, that looks ahead; its mouth is open `jaw` of the way, and its side fins are `flap` lifted (radians).
pub fn orca(fx: &mut Fx, at: &Pose, jaw: f64, flap: f64, sorted: P3, floor: Option<f64>) {
    let mut cut = Cut::new();
    // the fin on its back
    let fin = at.from((4.0, 0.0, 52.0));
    blade(&mut cut, &fin, 0.8, 4.8);
    cut.nearer(-70.0);
    // the side fin it shows: a big paddle, held out before its white belly
    let side = if Cut::seen(at, (0.0, 1.0, 0.0)) { 1.0 } else { -1.0 };
    {
        let (c, s) = (dmath::cos(flap), dmath::sin(flap));
        // (along the paddle, and across it toward its nose)
        let to = |long: f64, wide: f64| {
            (
                36.0 - long * s + wide * c,
                side * (36.0 + 0.1 * long),
                2.0 - long * c - wide * s,
            )
        };
        let root = [to(-4.0, 11.0), to(-6.0, -10.0)];
        let (front, back) = ([to(30.0, 20.0), to(62.0, 20.0)], [to(26.0, -18.0), to(60.0, -22.0)]);
        let tip = [to(84.0, 9.0), to(82.0, -10.0)];
        let mid = [to(28.0, 4.0), to(62.0, 1.0)];
        cut.part(4.8)
            .sheet(at, &[root[0], front[0], mid[0], root[1]], LIT)
            .sheet(at, &[front[0], front[1], mid[1], mid[0]], LIT)
            .sheet(at, &[front[1], tip[0], mid[1]], LIT)
            .sheet(at, &[root[1], mid[0], back[0]], SHADE)
            .sheet(at, &[mid[0], mid[1], back[1], back[0]], SHADE)
            .sheet(at, &[mid[1], tip[0], tip[1], back[1]], SHADE)
            .nearer(90.0);
    }
    // its lower jaw, white, with its teeth and its tongue
    if jaw > 0.04 {
        let low = at.from(HINGE).nosed(-0.72 * jaw);
        let ring = [
            ((-8.0, 0.0, -17.0), 27.0, 9.0),
            ((22.0, 0.0, -15.0), 21.0, 9.0),
            ((44.0, 0.0, -11.0), 13.0, 7.0),
            ((60.0, 0.0, -8.0), 5.0, 4.0),
        ];
        cut.part(4.4)
            .loft(&low, &ring, 8, |_, up, _| match up {
                u if u > 0.2 => Stone::plain(TONGUE),
                _ => WHITE,
            })
            .nearer(45.0);
        for i in 0..4 {
            let x = 12.0 + 12.5 * f64::from(i);
            for side in [-1.0, 1.0] {
                let y = side * (22.0 - 4.6 * f64::from(i));
                let z = -8.0 + 1.2 * f64::from(i);
                let tooth = [(x - 5.5, y, z), (x + 1.0, y, z + 12.0), (x + 6.5, y, z)];
                cut.sheet(&low, &tooth, Stone::plain(SHINE));
            }
        }
    }
    // its body: black, with a white chin, throat and belly, and a white flame up its side low down
    let gapes = jaw > 0.04;
    cut.part(5.2).loft(at, &BODY, 14, |i, up, _| match i {
        7.. if gapes && up < -0.2 => Stone::plain(MOUTH),
        7.. if up < -0.2 => WHITE,
        _ if up < -0.6 => WHITE,
        _ => BLACK,
    });
    for side in [-1.0, 1.0] {
        let on = |x: f64, u: f64| {
            let i = (1..BODY.len() - 1).rev().find(|&i| BODY[i].0.0 <= x).unwrap_or(1);
            let ((p, w0, h0), (q, w1, h1)) = (BODY[i], BODY[i + 1]);
            let k = (x - p.0) / (q.0 - p.0);
            let (w, h) = (lerp(w0, w1, k), lerp(h0, h1, k));
            (x, side * w * dmath::cos(u), lerp(p.2, q.2, k) + h * dmath::sin(u))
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
        // the white of its belly goes up its side in a flame
        let edge = [
            (88.0, -0.5),
            (52.0, -0.62),
            (18.0, -0.5),
            (-16.0, -0.16),
            (-52.0, 0.24),
            (-88.0, 0.42),
            (-120.0, 0.3),
            (-160.0, 0.0),
        ];
        let flank = |low: f64| {
            let back = edge.iter().rev().map(|&(x, _)| on(x, low));
            turned(edge.iter().map(|&(x, u)| on(x, u)).chain(back).collect())
        };
        cut.patch(at, &flank(-1.5), WHITE.1);
        cut.patch(at, &flank(-0.95), WHITE.0);
        // the big white patch over and behind its eye, and the eye
        cut.patch(at, &round((74.0, 0.56), (27.0, 0.33), -0.006), WHITE.0);
        let eye = on(108.0, 0.32);
        cut.dot(at, eye, (0.0, side, 0.0), 9.0, BLACK.0);
        cut.dot(at, eye, (0.0, side, 0.0), 6.8, EYE);
        cut.dot(at, moved(eye, (1.8, 0.0, 2.4)), (0.0, side, 0.0), 2.8, SHINE);
        if gapes {
            for i in 0..4 {
                let x = 98.0 + 13.0 * f64::from(i);
                let tooth = vec![
                    on(x + 6.5, -0.2),
                    on(x - 5.5, -0.2),
                    moved(on(x, -0.24), (0.0, 0.0, -13.0)),
                ];
                cut.patch(at, &turned(tooth), SHINE);
            }
        } else if Cut::seen(at, (0.0, side, 0.0)) {
            let mouth = [on(88.0, -0.02), on(100.0, -0.3), on(124.0, -0.26), on(148.0, -0.2)];
            cut.rod(at, &mouth, 2.6, 2.6, EYE);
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
    blade(&mut cut, at, 1.0, 4.6);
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
    cut.part(4.6).loft(at, &stem, 10, |_, _, _| BLACK);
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
        cut.part(4.6).sheet(&end, &fluke, BLACK);
        cut.nearer(12.0);
    }
    cut.draw(fx, sorted, floor);
}

/// White water, `k` of it, on the near side of what stands in the hole round `at`, `r` in half its width.
pub fn foam(fx: &mut Fx, at: (f64, f64), r: f64, k: f64, b: f64, seed: u32) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing((at.0, at.1 + 0.8 * r, 0.0), 0.0));
    let boils = |i: u32| 1.0 + 0.25 * wave(1.7 * b + dice(seed, i.into()));
    let mut heap = |n: u32, high: f64, size: f64, col: V3| {
        for i in 0..n {
            let a = dmath::PI * (f64::from(i) + 0.5) / f64::from(n);
            let (x, y) = (r * dmath::cos(a), 0.5 * r * (0.8 - dmath::sin(a)));
            t.dot((x, y + high * k), size * k * boils(i), col).flat();
        }
    };
    heap(7, 0.0, 17.0, ICE.1);
    heap(6, 7.0, 13.0, ICE.0);
    fx.tool(t);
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
