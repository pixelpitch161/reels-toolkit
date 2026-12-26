//! The hammers that fly: real piano hammers, their felt across the end of the handle like a T, as big as a ball. The light
//! stays at the upper left while they tumble.

use bf_picture::camera::Cam;
use bf_picture::img::Img;

use super::board::*;

const CREAM: [Rgb; 3] = [[250, 236, 206], [255, 252, 238], [204, 176, 132]];
const MAPLE: [Rgb; 3] = [[214, 146, 78], [248, 198, 128], [146, 86, 42]];

// The handle to the right, the head across it round x = 0; 40 pixels across and 54 long.
const HANDLE: [P2; 5] = [(2.0, -3.2), (44.0, -2.6), (46.0, 0.0), (44.0, 2.6), (2.0, 3.2)];
const WOOD: [P2; 6] = [
    (-6.0, -8.0),
    (6.0, -8.0),
    (7.0, 12.0),
    (5.5, 21.0),
    (-5.5, 21.0),
    (-7.0, 12.0),
];
/// Where the wrong note's felt is red.
const NOSE: [P2; 6] = [
    (-8.6, -14.0),
    (-7.0, -18.0),
    (-2.6, -21.5),
    (2.6, -21.5),
    (7.0, -18.0),
    (8.6, -14.0),
];
// The felt goes round the wood's end like a mitten: round in front, open behind.
const HEAD: [P2; 13] = [
    (-7.0, 9.0),
    (-11.0, 7.0),
    (-12.6, -2.0),
    (-11.0, -11.0),
    (-7.0, -18.0),
    (-2.6, -21.5),
    (2.6, -21.5),
    (7.0, -18.0),
    (11.0, -11.0),
    (12.6, -2.0),
    (11.0, 7.0),
    (7.0, 9.0),
    (0.0, 1.0),
];

/// One on board `b`: the middle of its head at `c`, turned by `deg` (0: its handle to the right), `k` times as large; the
/// wrong note's has a red nose.
pub(super) fn on(b: &mut Board, c: P2, deg: f64, k: f64, sour: bool) {
    let put = |p: &[P2]| placed(&turned(p, deg, (0.0, 0.0)), c, k);
    let w = 1.2 + 0.5 * k;
    let mut q = b.part(c, 56.0 * k, 56.0 * k);
    q.bevel(&put(&HANDLE), MAPLE, w * 0.8);
    q.outline(INK);
    let mut h = b.part(c, 56.0 * k, 56.0 * k);
    h.bevel(&put(&WOOD), MAPLE, w);
    h.bevel(&put(&HEAD), CREAM, w * 1.4);
    // a staple through it; the wrong note's felt is worn red where it hits
    if sour {
        h.bevel(&put(&NOSE), RED, w * 0.7);
    }
    let staple = put(&[(-7.4, -4.0), (7.4, -4.0)]);
    h.line(staple[0], staple[1], 1.6 * k.max(0.8), CREAM[2]);
    h.outline(INK);
    if k >= 1.4 {
        h.outline(INK);
    }
    q.stamp(&h);
    b.stamp(&q);
}

/// One with a very long handle, on board `b`: its head at `head`, the handle's end at `end`.
pub(super) fn pole(b: &mut Board, head: P2, end: P2) {
    let mid = lerp2(head, end, 0.5);
    let far = (end.0 - head.0).abs().max((end.1 - head.1).abs()) * 0.5 + 12.0;
    let mut q = b.part(mid, far, far);
    q.rod(head, end, 2.6, 2.2, MAPLE[0]);
    q.rod(
        (head.0 - 0.8, head.1 - 0.8),
        (end.0 - 0.8, end.1 - 0.8),
        0.9,
        0.8,
        MAPLE[1],
    );
    q.outline(INK);
    b.stamp(&q);
    let deg = bf_core::dmath::atan2(end.1 - head.1, end.0 - head.0) * 180.0 / bf_core::dmath::PI;
    on(b, head, deg, 0.8, false);
}

pub(super) fn hammer(arr: &mut Img<f32>, c: P2, deg: f64, k: f64, sour: bool) {
    let r = (58.0 * k).ceil() as i32;
    let mut b = Board::new(c, r, r);
    let mid = (c.0 - c.0.round(), c.1 - c.1.round());
    on(&mut b, mid, deg, k, sour);
    b.lay(arr);
}

/// Two hard strokes behind the wrong note's.
fn strokes(arr: &mut Img<f32>, c: P2, way: P2, k: f64) {
    let r = (62.0 * k) as i32;
    let mut b = Board::new(c, r, r);
    for (o, x0, x1) in [(-11.0, 24.0, 46.0), (9.0, 28.0, 54.0)] {
        let p = |x: f64| ((-way.0 * x - way.1 * o) * k, (-way.1 * x + way.0 * o) * k);
        b.line(p(x0), p(x1), 2.4, WHITE);
    }
    b.outline(INK);
    b.lay(arr);
}

/// One in the air over the ring point `q`, `h` high, on its way `way` (ring), with its shadow.
#[allow(clippy::too_many_arguments)]
pub(super) fn flying(arr: &mut Img<f32>, cam: &Cam, q: W2, way: W2, h: f64, deg: f64, k: f64, sour: bool) {
    shadow(arr, cam, q, 17.0 * k, 7.0 * k, 0.4);
    let c = px(cam, q, h);
    if sour {
        let d = px(cam, [q[0] + 0.2 * way[0], q[1] + 0.2 * way[1]], h);
        let l = bf_core::dmath::hypot(d.0 - c.0, d.1 - c.1).max(1e-6);
        strokes(arr, c, ((d.0 - c.0) / l, (d.1 - c.1) / l), k);
    }
    hammer(arr, c, deg, k, sour);
}
