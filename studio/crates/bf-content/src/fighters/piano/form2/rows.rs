//! Its rows of keys along the two back ropes, the lanes in front of them, the red A on the corner post and the bundle of
//! dynamite that is wired to it. Row 0 lies at the upper left rope, row 1 at the upper right one; a place on a row is `s`
//! keys from the top corner and `d` units into the ring.

use bf_core::dmath::{self, PI};
use bf_picture::camera::Cam;
use bf_picture::img::Img;

use super::super::keys;
use super::board::*;

/// The ring's half side, as it is drawn.
pub(super) const A: f64 = 3.0;
/// A key: from under the ropes to here into the ring, its thickness (units).
pub(super) const DEEP: f64 = 1.2;
const BACK: f64 = -0.2;
pub(super) const THICK: f64 = 0.26;
/// A black one: half its width, its length, how much higher it is.
const BW: f64 = 0.21;
const BD: f64 = 0.84;
const BH: f64 = 0.26;

/// The place `s`, `d` of row `row`, `h` high, on the picture.
pub(super) fn at(cam: &Cam, row: usize, s: f64, d: f64, h: f64) -> P2 {
    px(cam, keys::place(A, row, s, d), h)
}

/// Where a sole goes on a key: the free part of a white one, the middle of a black one. (Which end of a row the black keys
/// are at: [`turned`].)
pub(super) fn sole(cam: &Cam, row: usize, key: i64) -> P2 {
    if keys::black(key) {
        let d = if row == 0 { DEEP - 0.5 * BD } else { BACK + 0.6 * BD };
        at(cam, row, keys::along(key), d, THICK + 0.1)
    } else {
        let d = if row == 0 { 0.5 } else { 0.92 };
        at(cam, row, keys::along(key), d, 0.1)
    }
}

/// Seen from the upper left rope the row is turned round: its black keys are on the ring's side.
fn is_turned(row: usize) -> bool {
    row == 0
}

/// A row's keys at one moment.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Keys {
    /// How far each is pressed (by its number in [`keys`]; 0 to 1), and whether it is not there.
    pub(super) down: [f64; 10],
    pub(super) gone: [bool; 10],
    /// How far each is lifted (units: they jump).
    pub(super) lift: [f64; 10],
    /// Which half of them is a pixel higher: they chatter.
    pub(super) chatter: Option<i64>,
    /// How many of the six have come down so far.
    pub(super) open: f64,
    pub(super) soot: bool,
}

/// A block on the floor: its top and the two sides of it that are seen. `cols`: top, front, side.
#[allow(clippy::too_many_arguments)]
fn block(b: &mut Board, cam: &Cam, row: usize, s: [f64; 2], d: [f64; 2], h: [f64; 2], cols: [Rgb; 3], grow: f64) {
    let f = |i: usize, j: usize, k: usize| at(cam, row, s[i], d[j], h[k]);
    b.poly_by(&[f(0, 1, 0), f(1, 1, 0), f(1, 1, 1), f(0, 1, 1)], cols[1], grow);
    b.poly_by(&[f(1, 0, 0), f(1, 1, 0), f(1, 1, 1), f(1, 0, 1)], cols[2], grow);
    b.poly_by(&[f(0, 0, 1), f(1, 0, 1), f(1, 1, 1), f(0, 1, 1)], cols[0], grow);
}

/// Draws a row and its shadow.
pub(super) fn row(arr: &mut Img<f32>, cam: &Cam, row: usize, k: &Keys) {
    let n = (k.open.ceil() as i64).clamp(0, 6);
    if n == 0 {
        return;
    }
    // its shadow along the ring's side
    let up = k.open.min(6.0);
    let p = [
        at(cam, row, 0.0, DEEP, 0.0),
        at(cam, row, up, DEEP, 0.0),
        at(cam, row, up, DEEP + 0.22, 0.0),
        at(cam, row, 0.0, DEEP + 0.22, 0.0),
    ];
    let mut b = Board::over(&p, 2.0);
    b.poly(&p, [14, 8, 34]);
    b.lay_thin(arr, 0.38);
    let ivory = if k.soot {
        [[150, 146, 156], [104, 100, 114], [70, 66, 82]]
    } else {
        [IV[0], IV[2], [112, 124, 166]]
    };
    for key in 1..=n {
        let i = (key - 1) as f64;
        let j = key as usize;
        let box_ = [
            at(cam, row, i, BACK, 0.0),
            at(cam, row, i + 1.0, BACK, 0.0),
            at(cam, row, i + 1.0, DEEP, 0.0),
            at(cam, row, i, DEEP, 0.0),
            at(cam, row, i, BACK, 1.6),
            at(cam, row, i + 1.0, BACK, 1.6),
        ];
        let mut c = Board::over(&box_, 3.0);
        if k.gone[j] {
            c.poly(
                &[
                    at(cam, row, i + 0.06, BACK, 0.0),
                    at(cam, row, i + 0.94, BACK, 0.0),
                    at(cam, row, i + 0.94, DEEP, 0.0),
                    at(cam, row, i + 0.06, DEEP, 0.0),
                ],
                [36, 14, 34],
            );
            c.outline(INK);
            c.lay(arr);
            continue;
        }
        let p = k.down[j].clamp(0.0, 1.0);
        let g = (k.open - i).min(1.0);
        let shiver = k.chatter.is_some_and(|c| (key + c) % 2 == 0);
        let mut h = THICK * (1.0 - 0.72 * p) + k.lift[j] + if shiver { 0.035 } else { 0.0 };
        if g < 1.0 {
            // it drops the last bit into its place
            h += 0.9 * (1.0 - g);
        }
        let low = if g < 1.0 || k.lift[j] > 0.02 { h - THICK } else { 0.0 };
        let lit = p > 0.3;
        let cols = if lit { [BLUE[1], BLUE[0], BLUE[2]] } else { ivory };
        block(
            &mut c,
            cam,
            row,
            [i + 0.015, i + 0.985],
            [BACK, DEEP],
            [low, h],
            cols,
            0.2,
        );
        let line = |a: f64, b: f64, d0: f64, d1: f64| (at(cam, row, a, d0, h), at(cam, row, b, d1, h));
        let (p0, p1) = line(i + 0.1, i + 0.9, DEEP - 0.05, DEEP - 0.05);
        c.line(p0, p1, 1.4, if k.soot { [190, 186, 196] } else { WHITE });
        let (p0, p1) = line(i + 0.92, i + 0.92, BACK + 0.1, DEEP - 0.05);
        c.line(p0, p1, 1.4, if lit { BLUE[0] } else { IV[1] });
        c.outline(INK);
        c.lay(arr);
    }
    for key in [keys::CS, keys::DS, keys::FS] {
        let (s, j) = (keys::along(key), key as usize);
        if s >= n as f64 || k.gone[j] {
            continue;
        }
        let p = k.down[j].clamp(0.0, 1.0);
        let d = if is_turned(row) {
            [DEEP - BD, DEEP]
        } else {
            [BACK, BACK + BD]
        };
        let h = THICK + BH * (1.0 - 0.8 * p) + k.lift[j];
        let corners = [
            at(cam, row, s - BW, d[0], 0.0),
            at(cam, row, s + BW, d[1], 0.0),
            at(cam, row, s + BW, d[0], 0.0),
            at(cam, row, s - BW, d[1], 0.0),
            at(cam, row, s - BW, d[1], h),
            at(cam, row, s + BW, d[0], h),
            at(cam, row, s - BW, d[0], h),
            at(cam, row, s + BW, d[1], h),
        ];
        let mut c = Board::over(&corners, 3.0);
        let lit = p >= 0.3;
        let cols = if lit {
            [[60, 110, 210], [52, 58, 92], [14, 14, 24]]
        } else {
            [EB[0], [52, 58, 92], [14, 14, 24]]
        };
        let low = if k.lift[j] > 0.02 { h - BH } else { THICK * 0.8 };
        block(&mut c, cam, row, [s - BW, s + BW], d, [low, h], cols, 0.1);
        c.line(
            at(cam, row, s - BW + 0.08, d[0] + 0.08, h),
            at(cam, row, s - BW + 0.08, d[1] - 0.08, h),
            1.6,
            if lit { BLUE[1] } else { EB[1] },
        );
        c.outline(INK);
        c.lay(arr);
    }
}

/// The keylid: a flap of lacquer that is hinged along the rope and reaches a key and a bit to either side of `s`. `up`: how
/// far it stands up (1; 0: it lies over the keys), `shiver` its trembling (units).
pub(super) fn flap(arr: &mut Img<f32>, cam: &Cam, row: usize, s: f64, up: f64, shiver: f64) {
    const SIDE: f64 = 1.3;
    const LONG: f64 = DEEP + 0.3;
    let a = 0.5 * PI * up.clamp(0.0, 1.08);
    let (d, h) = (LONG * dmath::cos(a), LONG * dmath::sin(a));
    let (d0, h0) = (BACK - 0.05, THICK + BH + 0.06);
    let p = |x: f64, u: f64| at(cam, row, s + x + shiver * u, d0 + d * u, h0 + h * u);
    let q = [p(-SIDE, 0.0), p(SIDE, 0.0), p(SIDE, 1.0), p(-SIDE, 1.0)];
    let low: Vec<P2> = q.iter().map(|c| (c.0, c.1 + 4.0)).collect();
    let mut b = Board::over(&q, 9.0);
    b.poly(&low, LAC[0]);
    b.poly(&q, LAC[1]);
    b.poly(&[p(-0.9, 0.12), p(-0.45, 0.12), p(-0.1, 0.9), p(-0.55, 0.9)], LAC[2]);
    b.poly(&[p(0.0, 0.12), p(0.12, 0.12), p(0.47, 0.9), p(0.35, 0.9)], LAC[3]);
    b.path(&[q[0], q[3], q[2], q[1]], 1.8, RIM);
    for x in [-0.8, 0.8] {
        b.line(p(x - 0.16, 0.02), p(x + 0.16, 0.02), 4.0, BRASS[0]);
    }
    b.disc(p(0.0, 0.9), 2.6, BRASS[0]);
    b.outline2(INK);
    b.lay(arr);
}

/// The lane of one key, `u` of its length: two hard lines with ink under them; the wrong note's is red, and solid arrow heads
/// run down it (`run`: 0 to 1, from one to the next).
pub(super) fn lane(arr: &mut Img<f32>, cam: &Cam, row: usize, key: i64, sour: bool, u: f64, run: f64) {
    let s = keys::along(key);
    let (a, b) = (s - 0.5, s + 0.5);
    let far = DEEP + (2.0 * A - DEEP - 0.05) * u.clamp(0.0, 1.0);
    let w = if sour { 2.2 } else { 1.2 };
    let mut c = Board::over(
        &[
            at(cam, row, a, DEEP, 0.0),
            at(cam, row, b, DEEP, 0.0),
            at(cam, row, a, far, 0.0),
            at(cam, row, b, far, 0.0),
        ],
        6.0,
    );
    for s in [a + 0.04, b - 0.04] {
        let (p, q) = (at(cam, row, s, DEEP + 0.05, 0.0), at(cam, row, s, far, 0.0));
        c.line((p.0, p.1 + w), (q.0, q.1 + w), w, INK);
        c.line(p, q, w, if sour { RED[0] } else { WHITE });
    }
    if sour {
        for k in 0..5 {
            let d = DEEP + 0.1 + (f64::from(k) + run) * 1.15;
            if d + 0.8 > far {
                break;
            }
            let mut f = c.sub();
            f.poly(
                &[
                    at(cam, row, a + 0.2, d, 0.0),
                    at(cam, row, b - 0.2, d, 0.0),
                    at(cam, row, s, d + 0.72, 0.0),
                ],
                RED[0],
            );
            f.outline(WHITE);
            f.outline(INK);
            c.stamp(&f);
        }
    }
    c.lay(arr);
}

// ------------------------------------------------------------------ the red key and the bundle

/// The middle of the red key's top and the foot of the bundle on the picture: they go with the corner post.
pub(super) fn red_at(cam: &Cam) -> P2 {
    let post = px(cam, [-3.24, -3.24], 1.42);
    ((post.0 - 0.8).round(), (post.1 - 11.0).round())
}

pub(super) fn bundle_at(cam: &Cam) -> P2 {
    let r = red_at(cam);
    (r.0 + 72.0, r.1 + 30.0)
}

/// The red key's own shape round its middle, `y` lower: a white key that has a black one on either side of it.
pub(super) fn red_shape(y: f64) -> Vec<P2> {
    placed(
        &[
            (-8.0, -18.0),
            (8.0, -18.0),
            (9.4, 1.0),
            (16.6, 1.0),
            (18.0, 16.0),
            (-18.0, 16.0),
            (-16.6, 1.0),
            (-9.4, 1.0),
        ],
        (0.0, y),
        1.0,
    )
}

/// The red key on its iron plate over the corner post, with its neighbours: half a white key and a black one on either side,
/// so that everybody sees what it is. `sink`: pixels it is down (0 to 7); `glow` (0 to 1): how hot it is.
pub(super) fn red_key(c: P2, sink: f64, glow: f64) -> Board {
    let mut b = Board::new(c, 46, 40);
    b.poly(
        &[(-37.0, 17.0), (37.0, 17.0), (37.0, 27.0), (-37.0, 27.0)],
        [84, 90, 124],
    );
    b.line((-36.0, 26.0), (36.0, 26.0), 1.4, [54, 58, 84]);
    b.outline(INK);
    // the hollow it goes down into
    b.poly(&[(-15.0, -18.0), (15.0, -18.0), (18.0, 24.0), (-18.0, 24.0)], INK);
    let y = sink.round();
    let mut e = b.sub();
    let thick = 9.0 - 0.8 * sink;
    e.poly(
        &placed(
            &[(-18.0, 15.0), (18.0, 15.0), (18.0, 16.0 + thick), (-18.0, 16.0 + thick)],
            (0.0, y),
            1.0,
        ),
        RED[2],
    );
    let hot = |c: Rgb| -> Rgb {
        let to = |a: u8, z: f64| (f64::from(a) + (z - f64::from(a)) * glow.clamp(0.0, 1.0)) as u8;
        [to(c[0], 255.0), to(c[1], 116.0), to(c[2], 92.0)]
    };
    e.poly(&red_shape(y), hot(RED[0]));
    e.line((-17.0, y + 15.0), (17.0, y + 15.0), 2.0, [255, 118, 106]);
    e.line((-14.6, y + 3.0), (-15.6, y + 12.0), 1.6, RED[1]);
    e.line((-5.4, y - 15.0), (-6.0, y - 2.0), 2.4, RED[1]);
    e.outline(INK);
    b.stamp(&e);
    // half a white one on either side, and the black ones over the gaps
    for side in [-1.0, 1.0] {
        let f = |p: &[P2]| -> Vec<P2> { p.iter().map(|q| (side * q.0, q.1)).collect() };
        let mut w = b.sub();
        w.poly(&f(&[(19.0, 15.0), (35.0, 15.0), (35.0, 25.0), (19.0, 25.0)]), IV[2]);
        w.poly(
            &f(&[(15.0, -18.0), (28.0, -18.0), (35.0, 16.0), (19.0, 16.0), (17.6, 1.0)]),
            IV[0],
        );
        w.line((side * 20.0, 15.0), (side * 34.0, 15.0), 1.4, WHITE);
        w.outline(INK);
        b.stamp(&w);
        let mut k = b.sub();
        k.poly(&f(&[(10.6, 0.0), (21.0, 0.0), (21.4, 5.0), (10.8, 5.0)]), [52, 58, 92]);
        k.poly(&f(&[(9.0, -21.0), (17.6, -21.0), (21.0, 0.0), (10.6, 0.0)]), EB[0]);
        k.line((side * 13.4, -18.0), (side * 15.8, -4.0), 1.6, EB[1]);
        k.outline(INK);
        b.stamp(&k);
    }
    b
}

/// One stick of dynamite, its foot at (`x`, `y`).
fn stick(b: &mut Board, x: f64, y: f64, h: f64, w: f64) {
    let r = |b: &mut Board, x0: f64, x1: f64, col: Rgb| {
        b.poly_by(&[(x0, y - h), (x1, y - h), (x1, y), (x0, y)], col, 0.0);
    };
    r(b, x - w / 2.0, x + w / 2.0, RED[0]);
    r(b, x - w / 2.0, x - w / 2.0 + 2.0, RED[1]);
    r(b, x + w / 2.0 - 1.6, x + w / 2.0, RED[2]);
    b.ellipse((x, y - h), w / 2.0, 2.0, [250, 206, 170]);
}

/// The wire from the red key to the bundle: its points.
fn wire(key: P2, to: P2) -> Vec<P2> {
    (0..=32)
        .map(|i| {
            let t = f64::from(i) / 32.0;
            let q = lerp2((key.0 + 34.0, key.1 + 22.0), (to.0 - 14.0, to.1 - 26.0), t);
            let loops = 5.0 * dmath::sin(PI * t);
            let a = t * 6.0 * PI;
            (
                q.0 + loops * dmath::sin(a),
                q.1 + 9.0 * dmath::sin(PI * t) - loops * dmath::cos(a),
            )
        })
        .collect()
}

/// The bundle of `n` sticks on board `b`, its foot at `c`, wired to the red key at `key`; `spark`: how far along the wire
/// (0 to 1) one runs.
pub(super) fn dynamite_on(b: &mut Board, c: P2, n: usize, key: Option<P2>, spark: Option<f64>) {
    if let Some(key) = key {
        let p = wire(key, c);
        let mut w = b.sub();
        w.path(&p, 2.0, [255, 214, 60]);
        w.outline(INK);
        b.stamp(&w);
        if let Some(u) = spark {
            let q = p[((u * 32.0).round() as usize).min(32)];
            let mut s = b.part(q, 12.0, 12.0);
            s.poly(&star(q, 9.0, 3.6, 6, 7.0 * u), WHITE);
            s.disc(q, 3.0, [255, 214, 84]);
            s.outline([226, 84, 20]);
            b.stamp(&s);
        }
    }
    let far: &[f64] = &[-9.0, 0.0, 9.0][..n.saturating_sub(2).min(3)];
    for (back, xs) in [(4.0, far), (0.0, &[-4.5, 4.5][..])] {
        for dx in xs {
            let mut q = b.part((c.0, c.1 - 14.0), 30.0, 30.0);
            stick(&mut q, c.0 + dx, c.1 - back, 28.0, 9.0);
            q.outline(INK);
            b.stamp(&q);
        }
    }
    for dy in [-22.0, -10.0] {
        let y = c.1 + dy;
        b.poly(
            &[
                (c.0 - 14.0, y),
                (c.0 + 14.0, y),
                (c.0 + 14.0, y + 4.0),
                (c.0 - 14.0, y + 4.0),
            ],
            [30, 30, 44],
        );
        b.line((c.0 - 13.0, y + 1.0), (c.0 + 13.0, y + 1.0), 1.0, [104, 108, 140]);
    }
}

pub(super) fn dynamite(c: P2, n: usize, key: Option<P2>, spark: Option<f64>) -> Board {
    let mut p = vec![(c.0 - 20.0, c.1 - 34.0), (c.0 + 20.0, c.1 + 4.0)];
    p.extend(key);
    let mut b = Board::over(&p, 24.0);
    dynamite_on(&mut b, c, n, key, spark);
    b
}
