//! CHOPSTICKS in the picture: it jumps, a white and a black key fly out of its other row and grow under its feet into two
//! giant chopsticks, and on those it walks the ring like on stilts.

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
/// Beats until the keys are under its feet, and until they have grown down to the floor.
const THERE: f64 = 0.8;
const GROWN: f64 = 1.35;
/// Seconds they take to fly back into the row.
const BACK: f64 = 0.45;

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

/// The two tips on the picture, left and right: with every tap it sets one before the other.
pub(super) fn tips(s: &Sticks, cam: &Cam, t: f64) -> Option<[P2; 2]> {
    let (q, gap, up) = now(s, t)?;
    let i = s.taps.partition_point(|a| *a <= t);
    let holds = s.grip.is_some_and(|g| t > g) && s.slip.is_none_or(|z| t < z);
    let next = s.taps.get(i).filter(|_| i > 0 && !holds);
    let one = |foot: usize| {
        let side = if foot == 0 { -1.0 } else { 1.0 };
        let p = [q[0] + side * 0.5 * gap * X[0], q[1] + side * 0.5 * gap * X[1]];
        let c = px(cam, p, 0.05 + up);
        let step = next.map_or(0.0, |n| 15.0 * hill(n - 0.46 * s.beat, *n, t));
        let step = if i % 2 == foot { step } else { 0.0 };
        // (the one behind them kicks, and swings a long way after them)
        let kick = s.flick.map_or((0.0, 0.0), |(t0, way)| {
            let dx = if way[0] > way[1] { 1.0 } else { -1.0 };
            let u = hill(t0 - 0.12, t0 + 0.5, t) * f64::from(u8::from((dx < 0.0) == (foot == 1)));
            (74.0 * dx * u, -26.0 * u)
        });
        (c.0 + kick.0, c.1 + kick.1 - step)
    };
    Some([one(0), one(1)])
}

/// Where its soles are on them, `c` the middle of its ball: the wider the sticks, the wider its legs.
pub(super) fn tops(s: &Sticks, cam: &Cam, t: f64, c: P2) -> [P2; 2] {
    let half = tips(s, cam, t).map_or(30.0, |[a, b]| 0.5 * (b.0 - a.0).abs());
    let w = 10.0 + 0.55 * (half - 26.0).clamp(0.0, 46.0);
    let y = c.1 + 53.0 - 0.012 * w * w;
    [(c.0 - w, y), (c.0 + w, y)]
}

/// How deep the middle between the tips is.
pub(super) fn depth(s: &Sticks, cam: &Cam, t: f64) -> f64 {
    now(s, t).map_or(f64::MAX, |(q, _, up)| deep(cam, q, 0.6 + up))
}

/// One stick from `tip` up to its sole at `top`: a whole key, thin at its tip.
fn stick(tip: P2, top: P2, white: bool) -> Board {
    let (dx, dy) = (top.0 - tip.0, top.1 - tip.1);
    let l = (dx * dx + dy * dy).sqrt().max(1.0);
    let (u, n) = ((dx / l, dy / l), (-dy / l, dx / l));
    let p = |a: f64, w: f64| (tip.0 + u.0 * a + n.0 * w, tip.1 + u.1 * a + n.1 * w);
    let (w0, w1) = if white { (4.5, 9.5) } else { (4.0, 8.0) };
    let cols = if white {
        [IV[0], WHITE, IV[2]]
    } else {
        [[52, 56, 90], [112, 124, 176], INK]
    };
    let mut b = Board::over(&[tip, top], 18.0);
    b.bevel(&[p(0.0, -w0), p(l, -w1), p(l, w1), p(0.0, w0)], cols, 2.8);
    b.poly(&[p(0.0, -w0), p(5.0, -w0), p(5.0, w0), p(0.0, w0)], cols[2]);
    if !white {
        // (a black one has to show against the dark hall)
        for w in [-1.0, 1.0] {
            b.line(p(2.0, w * w0), p(l, w * w1), 1.4, RIM);
        }
    }
    b.outline2(INK);
    b
}

/// The left one, or the right one, if it is there; `c`: the middle of its ball.
fn board(s: &Sticks, cam: &Cam, t: f64, c: P2, i: usize) -> Option<Board> {
    let x = (t - s.t0) / s.beat;
    if x < THERE || t >= s.off {
        return None;
    }
    let (tip, top) = (tips(s, cam, t)?[i], tops(s, cam, t, c)[i]);
    let grown = ss(THERE - 0.05, GROWN, x);
    let tip = lerp2((lerp(top.0, tip.0, 0.2), top.1 + 30.0), tip, grown);
    Some(stick(tip, top, i == 0))
}

/// Both of them.
pub(super) fn boards(s: &Sticks, cam: &Cam, t: f64, c: P2) -> Vec<Board> {
    [1, 0].into_iter().filter_map(|i| board(s, cam, t, c, i)).collect()
}

/// The shadows of their tips on the floor.
pub(super) fn shadows(arr: &mut Img<f32>, s: &Sticks, cam: &Cam, t: f64) {
    let Some((q, gap, up)) = now(s, t).filter(|_| t < s.off) else {
        return;
    };
    let k = ss(0.3, 1.0, (t - s.t0) / s.beat) * (1.0 - 0.2 * up);
    for side in [-0.5, 0.5] {
        let p = [q[0] + side * gap * X[0], q[1] + side * gap * X[1]];
        shadow(arr, cam, p, 9.0 * k, 4.0 * k, 0.4);
    }
    // (and its own, between them: it is up there)
    let c = [q[0] - 0.64, q[1] - 0.64];
    shadow(arr, cam, c, 20.0 * k, 8.0 * k, 0.3);
}

/// The black one behind whoever is between them, the white one before.
pub(super) fn draw(arr: &mut Img<f32>, s: &Sticks, cam: &Cam, t: f64, c: P2, front: bool) {
    let Some([left, right]) = tips(s, cam, t) else { return };
    if let Some(b) = board(s, cam, t, c, usize::from(!front)) {
        b.lay(arr);
    }
    if !front {
        return;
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
            bang(arr, (mid.0, mid.1 - 20.0), r, 8);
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

/// The two keys on their way out of the row to its feet; and back again, when it has hopped off.
pub(super) fn flying(arr: &mut Img<f32>, s: &Sticks, cam: &Cam, t: f64, c: P2) {
    for (i, key) in TAKEN.into_iter().enumerate() {
        let row = at(cam, s.row, keys::along(key), 0.5, THICK);
        let go = (t - s.t0 - 0.05 * i as f64) / (THERE * s.beat - 0.05);
        let back = (t - s.off - 0.05 * i as f64) / BACK;
        let (p, k, deg) = if (0.0..1.0).contains(&go) && t < s.off {
            let foot = tops(s, cam, t, c)[i];
            let to = (foot.0, foot.1 + 14.0);
            let q = lerp2(row, to, go * go * (3.0 - 2.0 * go));
            ((q.0, q.1 - 40.0 * hill(0.0, 1.0, go)), 1.0, 720.0 * (1.0 - go))
        } else if (0.0..1.0).contains(&back) {
            // they topple to either side, and off they go
            let Some(tip) = tips(s, cam, s.off - 1e-6) else {
                continue;
            };
            let from = (tip[i].0 + [-24.0, 24.0][i], tip[i].1 - 46.0);
            let q = lerp2(from, row, back * back * (3.0 - 2.0 * back));
            (
                (q.0, q.1 - 46.0 * hill(0.0, 1.0, back)),
                1.9 - 0.9 * back,
                [-1.0, 1.0][i] * 720.0 * back,
            )
        } else {
            continue;
        };
        let (w, l) = if i == 0 { (9.0, 24.0) } else { (6.0, 17.0) };
        let q = turned(&[(-w, -l * k), (w, -l * k), (w, l * k), (-w, l * k)], deg, (0.0, 0.0));
        let q = placed(&q, p, 1.0);
        let mut b = Board::over(&q, 4.0);
        let cols = if i == 0 {
            [IV[0], WHITE, IV[2]]
        } else {
            [[52, 56, 90], [112, 124, 176], INK]
        };
        b.bevel(&q, cols, 3.0);
        b.outline(INK);
        b.lay(arr);
    }
}
