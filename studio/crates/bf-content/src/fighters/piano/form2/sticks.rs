//! CHOPSTICKS in the picture: a white and a black key fly out of its other row and come down from the top of the picture as
//! two giant chopsticks. Its feet play them, a foot each.

use bf_core::dmath;
use bf_picture::camera::Cam;
use bf_picture::img::Img;

use super::super::keys;
use super::board::*;
use super::read::Sticks;
use super::rows::{THICK, at};

/// Across the screen to the right, in the ring's axes.
const X: W2 = [std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2];
/// The two keys that become them.
pub(super) const TAKEN: [i64; 2] = [keys::G, keys::FS];
/// The keys its feet play in the four parts, the left hand's first.
pub(super) const FEET: [[i64; 2]; 4] = [
    [keys::F, keys::G],
    [keys::E, keys::G],
    [keys::C, keys::G],
    [keys::B, keys::G],
];
/// Seconds they take to fly out of the picture.
const LEAVES: f64 = 0.5;

/// Where the tips are: when, their middle, how far apart, how high.
fn now(s: &Sticks, t: f64) -> Option<(W2, f64, f64)> {
    let i = s.at.partition_point(|a| a.0 <= t).checked_sub(1)?;
    let a = s.at[i];
    let Some(b) = s.at.get(i + 1) else {
        return Some((a.1, a.2, a.3));
    };
    let u = ((t - a.0) / (b.0 - a.0).max(1e-6)).clamp(0.0, 1.0);
    let q = lerp2((a.1[0], a.1[1]), (b.1[0], b.1[1]), u);
    Some(([q.0, q.1], lerp(a.2, b.2, u), lerp(a.3, b.3, u)))
}

/// Whether they are to be seen at `t`.
pub(super) fn seen(s: &Sticks, t: f64) -> bool {
    t >= s.t0 && t < s.end + 0.3
}

/// The two tips on the picture, left and right.
pub(super) fn tips(s: &Sticks, cam: &Cam, t: f64) -> Option<[P2; 2]> {
    let (q, gap, up) = now(s, t)?;
    let one = |side: f64| {
        let p = [q[0] + side * 0.5 * gap * X[0], q[1] + side * 0.5 * gap * X[1]];
        let c = px(cam, p, 0.6 + up);
        // (once they have flicked somebody away they swing after them)
        let swing = s.flick.map_or(0.0, |(t0, way)| {
            let dx = if way[0] > way[1] { 1.0 } else { -1.0 };
            52.0 * dx * hill(t0 - 0.1, t0 + 0.45, t)
        });
        (c.0 + swing, c.1 + 6.0)
    };
    Some([one(-1.0), one(1.0)])
}

/// How deep the middle between the tips is.
pub(super) fn depth(s: &Sticks, cam: &Cam, t: f64) -> f64 {
    now(s, t).map_or(f64::MAX, |(q, _, up)| deep(cam, q, 0.6 + up))
}

/// One stick: a whole key, 15 pixels wide at its tip and 30 at the end that leaves the picture; its wood shows on the
/// narrow side.
fn stick(tip: P2, x_top: f64, white: bool) -> Board {
    let up = tip.1 + 46.0;
    let top = (tip.0 + (x_top - tip.0).clamp(-0.62 * up, 0.62 * up), -46.0);
    let (dx, dy) = (top.0 - tip.0, top.1 - tip.1);
    let l = (dx * dx + dy * dy).sqrt();
    let (u, n) = ((dx / l, dy / l), (-dy / l, dx / l));
    let p = |a: f64, w: f64| (tip.0 + u.0 * a + n.0 * w, tip.1 + u.1 * a + n.1 * w);
    let (w0, w1) = if white { (7.5, 15.0) } else { (6.0, 11.0) };
    let cols = if white {
        [IV[0], WHITE, IV[2]]
    } else {
        [[52, 56, 90], [112, 124, 176], INK]
    };
    let mut b = Board::over(&[tip, top], 18.0);
    b.bevel(&[p(0.0, -w0), p(l, -w1), p(l, w1), p(0.0, w0)], cols, 3.4);
    b.poly(&[p(0.0, -w0), p(4.0, -w0), p(4.0, w0), p(0.0, w0)], cols[2]);
    if !white {
        // (a black one has to show against the dark hall)
        for w in [-1.0, 1.0] {
            b.line(p(2.0, w * w0), p(l, w * w1), 1.6, RIM);
        }
    }
    b.outline2(INK);
    b
}

/// Both of them.
pub(super) fn boards(s: &Sticks, cam: &Cam, t: f64) -> Vec<Board> {
    let Some([left, right]) = tips(s, cam, t) else {
        return Vec::new();
    };
    [(right, 348.0, false), (left, 252.0, true)]
        .into_iter()
        .filter(|a| a.0.1 > -8.0)
        .map(|(tip, top, white)| stick(tip, top, white))
        .collect()
}

/// The shadows of their tips on the floor.
pub(super) fn shadows(arr: &mut Img<f32>, s: &Sticks, cam: &Cam, t: f64) {
    let Some((q, gap, up)) = now(s, t).filter(|a| a.2 < 5.0) else {
        return;
    };
    let k = 1.0 - 0.1 * up;
    for side in [-0.5, 0.5] {
        let p = [q[0] + side * gap * X[0], q[1] + side * gap * X[1]];
        shadow(arr, cam, p, 11.0 * k, 4.5 * k, 0.34);
    }
}

/// The black one behind whoever is between them, the white one before.
pub(super) fn draw(arr: &mut Img<f32>, s: &Sticks, cam: &Cam, t: f64, front: bool) {
    let Some([left, right]) = tips(s, cam, t) else { return };
    if !front {
        if right.1 > -8.0 {
            stick(right, 348.0, false).lay(arr);
        }
        return;
    }
    if left.1 > -8.0 {
        stick(left, 252.0, true).lay(arr);
    }
    // what they do to the floor, and to the air between them
    for &(t0, q) in &s.dunks {
        let u = (t - t0) / 0.26;
        if (0.0..1.0).contains(&u) {
            ring(arr, px(cam, q, 0.05), 22.0 + 44.0 * u, 1.0 - u);
        }
    }
    let mid = lerp2(left, right, 0.5);
    let clack = |t0: f64, r: f64, arr: &mut Img<f32>| {
        if (0.0..0.1).contains(&(t - t0)) {
            bang(arr, (mid.0, mid.1 - 6.0), r, 8);
        }
    };
    if let Some(t0) = s.slip {
        clack(t0 + 0.05, 15.0, arr);
    }
    if let Some((t0, got)) = s.clap {
        clack(t0, if got { 34.0 } else { 20.0 }, arr);
    }
}

/// Splashes of a dunk: short strokes round the place, flying outward.
fn ring(arr: &mut Img<f32>, c: P2, r: f64, k: f64) {
    let mut b = Board::over(&[(c.0 - r, c.1 - r), (c.0 + r, c.1 + r)], 14.0);
    for i in 0..9 {
        let a = dmath::TAU * f64::from(i) / 9.0 + 0.2;
        let (x, y) = (dmath::cos(a), 0.62 * dmath::sin(a));
        let len = 3.0 + 11.0 * k;
        b.rod(
            (c.0 + x * r, c.1 + y * r),
            (c.0 + x * (r + len), c.1 + y * (r + len)),
            2.4 * k + 0.5,
            0.6,
            WHITE,
        );
    }
    b.outline(INK);
    b.lay(arr);
}

/// The two keys on their way out of the row, up and out of the picture, growing.
pub(super) fn leaving(arr: &mut Img<f32>, s: &Sticks, cam: &Cam, t: f64) {
    for (i, key) in TAKEN.into_iter().enumerate() {
        let t0 = s.t0 + 0.08 * i as f64;
        let u = (t - t0) / LEAVES;
        if !(0.0..1.0).contains(&u) {
            continue;
        }
        let from = at(cam, s.row, keys::along(key), 0.5, THICK);
        let to = ([252.0, 348.0][i], -40.0);
        let c = (
            lerp(from.0, to.0, u * u),
            lerp(from.1, to.1, u * u) - 26.0 * hill(0.0, 0.6, u),
        );
        let (w, l) = if i == 0 { (9.0, 24.0) } else { (6.0, 17.0) };
        let k = 1.0 + 0.8 * u;
        let p = turned(
            &[(-w * k, -l * k), (w * k, -l * k), (w * k, l * k), (-w * k, l * k)],
            540.0 * u * u + 40.0,
            (0.0, 0.0),
        );
        let mut b = Board::over(&placed(&p, c, 1.0), 4.0);
        let cols = if i == 0 {
            [IV[0], WHITE, IV[2]]
        } else {
            [[52, 56, 90], [112, 124, 176], INK]
        };
        b.bevel(&placed(&p, c, 1.0), cols, 3.0);
        b.outline(INK);
        b.lay(arr);
    }
}
