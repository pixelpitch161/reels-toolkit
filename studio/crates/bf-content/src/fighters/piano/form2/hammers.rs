//! The hammers that fly: real piano hammers, their felt across the end of the handle like a T, as big as a ball. The light
//! stays at the upper left while they tumble.

use bf_picture::camera::Cam;
use bf_picture::img::Img;

use super::board::*;

const CREAM: [Rgb; 3] = [[250, 236, 206], [255, 252, 238], [204, 176, 132]];
const MAPLE: [Rgb; 3] = [[214, 146, 78], [248, 198, 128], [146, 86, 42]];
const CORE: [Rgb; 3] = [[84, 156, 255], [176, 214, 255], [40, 92, 200]];

// The handle to the right, the head across it round x = 0; 40 pixels across and 54 long.
const HANDLE: [P2; 5] = [(2.0, -3.2), (44.0, -2.6), (46.0, 0.0), (44.0, 2.6), (2.0, 3.2)];
const WOOD: [P2; 4] = [(-5.0, 9.0), (5.5, 9.0), (6.5, 20.0), (-6.0, 20.0)];
const HEAD: [P2; 10] = [
    (-6.5, 12.0),
    (-9.0, 2.0),
    (-8.5, -9.0),
    (-6.0, -16.5),
    (-2.8, -20.0),
    (2.8, -20.0),
    (6.0, -16.5),
    (8.5, -9.0),
    (9.0, 2.0),
    (7.0, 12.0),
];
const HEART: [P2; 7] = [
    (-2.6, 12.0),
    (-3.6, 0.0),
    (-2.4, -9.0),
    (0.0, -12.0),
    (2.4, -9.0),
    (3.6, 0.0),
    (3.0, 12.0),
];

/// One on board `b`: the middle of its head at `c`, turned by `deg` (0: its handle to the right), `k` times as large; the
/// wrong note's has a red core.
pub(super) fn on(b: &mut Board, c: P2, deg: f64, k: f64, sour: bool) {
    let put = |p: &[P2]| placed(&turned(p, deg, (0.0, 0.0)), c, k);
    let w = 1.2 + 0.5 * k;
    let mut q = b.part(c, 56.0 * k, 56.0 * k);
    q.bevel(&put(&HANDLE), MAPLE, w * 0.8);
    q.outline(INK);
    let mut h = b.part(c, 56.0 * k, 56.0 * k);
    h.bevel(&put(&WOOD), MAPLE, w);
    h.bevel(&put(&HEAD), CREAM, w * 1.4);
    h.bevel(&put(&HEART), if sour { RED } else { CORE }, w * 0.7);
    h.outline(INK);
    if k >= 1.4 {
        h.outline(INK);
    }
    q.stamp(&h);
    b.stamp(&q);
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
pub(super) fn flying(arr: &mut Img<f32>, cam: &Cam, q: W2, way: W2, h: f64, deg: f64, k: f64, sour: bool) {
    shadow(arr, cam, q, 17.0 * k, 7.0 * k, 0.4);
    let c = px(cam, q, h);
    if sour {
        let d = px(cam, [q[0] + 0.2 * way[0], q[1] + 0.2 * way[1]], h);
        let l = (d.0 - c.0).hypot(d.1 - c.1).max(1e-6);
        strokes(arr, c, ((d.0 - c.0) / l, (d.1 - c.1) / l), k);
    }
    hammer(arr, c, deg, k, sour);
}
