//! The red key's corner once it has gone off: KABOOM in five steps, what flies out of it, the crowd black with soot, the stump
//! that smokes for the rest of the fight, and the keys of its row that come down again one by one.

use bf_core::dmath::{self, PI};
use bf_picture::camera::Cam;
use bf_picture::img::Img;

use super::super::keys;
use super::board::*;
use super::read::{Data, Plank};
use super::rows::red_shape;

// four palettes of cloud: outline, dark, middle, light
pub(super) const FIRE: [Rgb; 4] = [[104, 26, 18], [255, 168, 40], [255, 222, 92], [255, 252, 222]];
const FIRE2: [Rgb; 4] = [[74, 18, 24], [206, 48, 30], [255, 126, 34], [255, 206, 78]];
const SOOT: [Rgb; 4] = [[14, 12, 20], [40, 36, 50], [70, 64, 84], [108, 100, 122]];
pub(super) const PUFF: [Rgb; 4] = [[58, 54, 72], [104, 98, 120], [146, 140, 162], [196, 192, 208]];

/// Pictures after the A (30 a second) at which each step begins: the star, the fire, the big one, the soot, the holes, the
/// stump.
const STEPS: [f64; 6] = [0.0, 1.0, 3.0, 7.0, 14.0, 24.0];
/// Seconds after the A at which its lid opens again, and at which it is black.
pub(super) const OPENS: f64 = 14.0 / 30.0;

/// A cartoon cloud: `n` round lobes on a ring and one in the middle, three hard shades, the light always at the upper left.
pub(super) fn billow(b: &mut Board, c: P2, r: f64, n: usize, pal: [Rgb; 4], seed: f64) {
    let mut lobes = vec![(c.0, c.1, r * 0.72)];
    for i in 0..n {
        let a = dmath::TAU * i as f64 / n as f64 + seed;
        let k = 0.62 + 0.1 * dmath::sin(3.7 * i as f64 + seed * 5.0);
        lobes.push((
            c.0 + r * k * dmath::cos(a),
            c.1 + r * k * 0.86 * dmath::sin(a),
            r * (0.4 + 0.07 * dmath::sin(2.3 * i as f64 + seed)),
        ));
    }
    let mut q = b.part(c, r * 1.3 + 6.0, r * 1.3 + 6.0);
    for &(x, y, l) in &lobes {
        q.disc((x, y), l, pal[1]);
    }
    for &(x, y, l) in &lobes {
        q.disc((x - l * 0.12, y - l * 0.14), l * 0.8, pal[2]);
    }
    for &(x, y, l) in &lobes[1..] {
        if x < c.0 + r * 0.45 && y < c.1 + r * 0.35 {
            q.disc((x - l * 0.26, y - l * 0.3), l * 0.46, pal[3]);
        }
    }
    q.outline2(pal[0]);
    b.stamp(&q);
}

/// What flies: 0 a plank of lacquer, 1 a white key, 2 a black key, 3 a curled string.
pub(super) fn bit(b: &mut Board, c: P2, deg: f64, kind: usize, k: f64) {
    let mut q = b.part(c, 32.0 * k, 32.0 * k);
    if kind == 3 {
        let p: Vec<P2> = (0..22)
            .map(|i| {
                let i = f64::from(i);
                (
                    (4.0 + i * 0.5) * dmath::cos(i * 0.7) * k,
                    (4.0 + i * 0.5) * dmath::sin(i * 0.7) * k,
                )
            })
            .collect();
        q.path(&placed(&turned(&p, deg, (0.0, 0.0)), c, 1.0), 1.6, GOLD[1]);
        q.outline(INK);
        b.stamp(&q);
        return;
    }
    let (w, h, cols) = [
        (19.0, 5.0, [[62, 74, 128], RIM, LAC[0]]),
        (17.0, 5.0, [IV[0], WHITE, IV[2]]),
        (12.0, 3.6, [[44, 46, 72], EB[1], INK]),
    ][kind];
    let p: Vec<P2> = if kind == 0 {
        vec![
            (-w, -h),
            (w - 3.0, -h),
            (w, -h * 0.2),
            (w - 4.0, h),
            (-w, h),
            (-w + 3.0, 0.0),
        ]
    } else {
        vec![(-w, -h), (w, -h), (w, h), (-w, h)]
    };
    q.bevel(&placed(&turned(&p, deg, (0.0, 0.0)), c, k), cols, 2.2);
    q.outline(INK);
    b.stamp(&q);
}

/// The red key off its plate, on board `b`: `fuse`: a last stick hangs on it, with this much of its fuse left (pixels).
pub(super) fn loose_key(b: &mut Board, c: P2, deg: f64, fuse: Option<(f64, f64)>) {
    let mut q = b.part(c, 40.0, 48.0);
    if let Some((left, t)) = fuse {
        let foot = turn((c.0 + 16.0, c.1 + 12.0), deg, c);
        let top = turn((c.0 + 16.0, c.1 - 14.0), deg, c);
        q.rod(foot, top, 4.5, 4.5, RED[0]);
        q.rod((foot.0 - 2.0, foot.1), (top.0 - 2.0, top.1), 1.2, 1.2, RED[1]);
        q.line(
            (top.0 - 5.0, top.1 + 9.0),
            (top.0 + 5.0, top.1 + 9.0),
            4.0,
            [30, 30, 44],
        );
        if left > 0.0 {
            q.line(top, (top.0, top.1 - left), 1.6, [255, 214, 60]);
        }
        q.outline(INK);
        if left > 0.0 {
            let tip = (top.0, top.1 - left - 2.0);
            let mut s = q.part(tip, 14.0, 14.0);
            s.poly(&star(tip, 9.0 + 1.5 * dmath::sin(40.0 * t), 3.6, 6, 9.0 * t), WHITE);
            s.disc(tip, 2.8, [255, 214, 84]);
            s.outline([226, 84, 20]);
            q.stamp(&s);
        }
    }
    let mut e = b.part(c, 40.0, 48.0);
    e.bevel(&placed(&turned(&red_shape(1.0), deg, (0.0, 0.0)), c, 1.0), RED, 3.0);
    e.outline2(INK);
    q.stamp(&e);
    b.stamp(&q);
}

/// What stays for the rest of the fight: the bent iron plate, a sooty hole and a thread of smoke. `puff`: seconds since a
/// foot stepped on it, or since it threw a hammer.
pub(super) fn stump(arr: &mut Img<f32>, at: P2, t: f64, puff: Option<f64>) {
    let (x, y) = at;
    let mut c = Board::new(at, 60, 100);
    let o = |dx: f64, dy: f64| (dx, dy);
    let up = (t * 7.0).rem_euclid(9.0);
    for i in 0..6 {
        let dy = 7.0 - 9.0 * f64::from(i) - up;
        let r = 6.0 - 0.13 * (7.0 - dy);
        let p = o(6.0 * dmath::sin(0.16 * dy + 1.3 * t), dy);
        if r > 1.0 {
            let mut q = c.part(p, 12.0, 12.0);
            q.disc(p, r, PUFF[2]);
            q.disc((p.0 - r * 0.3, p.1 - r * 0.3), r * 0.45, PUFF[3]);
            q.outline(PUFF[0]);
            c.stamp(&q);
        }
    }
    let mut b = c.sub();
    b.poly(
        &[
            (-36.0, 17.0),
            (-39.0, 7.0),
            (-29.0, 13.0),
            (-23.0, 9.0),
            (-15.0, 14.0),
            (-12.0, 8.0),
            (-5.0, 15.0),
            (3.0, 9.0),
            (8.0, 15.0),
            (17.0, 7.0),
            (24.0, 13.0),
            (33.0, 9.0),
            (37.0, 17.0),
            (37.0, 27.0),
            (-36.0, 27.0),
        ],
        [54, 50, 66],
    );
    b.poly(&[(-15.0, 18.0), (15.0, 18.0), (12.0, 23.0), (-12.0, 23.0)], INK);
    b.line((-35.0, 26.0), (36.0, 26.0), 1.4, [110, 108, 132]);
    b.outline(INK);
    c.stamp(&b);
    c.lay(arr);
    if let Some(since) = puff.filter(|s| (0.0..0.5).contains(s)) {
        let mut b = Board::new((x, y + 4.0 - 40.0 * since), 60, 60);
        if since < 0.4 {
            billow(&mut b, (0.0, 0.0), 14.0 + 34.0 * since, 7, PUFF, 3.0 * since);
        } else {
            for (dx, dy) in [(-16.0, 4.0), (12.0, -6.0), (2.0, 12.0)] {
                b.disc((dx, dy), 6.0, PUFF[2]);
            }
            b.outline(PUFF[0]);
        }
        b.lay(arr);
    }
}

/// Twenty heads in the soot, where the front rows sit left and right of the corner.
const HEADS: [P2; 20] = [
    (28.0, 96.0),
    (52.0, 74.0),
    (60.0, 112.0),
    (84.0, 90.0),
    (96.0, 58.0),
    (112.0, 108.0),
    (128.0, 78.0),
    (140.0, 48.0),
    (152.0, 98.0),
    (166.0, 66.0),
    (188.0, 88.0),
    (198.0, 52.0),
    (214.0, 104.0),
    (226.0, 74.0),
    (244.0, 48.0),
    (252.0, 100.0),
    (276.0, 82.0),
    (292.0, 112.0),
    (306.0, 66.0),
    (328.0, 94.0),
];

/// The crowd round the corner is black (in two hard steps), and out of it look white eyes, at `to`.
pub(super) fn soot_crowd(arr: &mut Img<f32>, cam: &Cam, red: P2, t: f64, to: P2) {
    // only over the two back edges of the ring's apron
    let edge = |q: W2| px(cam, q, 0.0);
    let (top, left, right) = (edge([-3.45, -3.45]), edge([-3.45, 3.45]), edge([3.45, -3.45]));
    let line = |x: f64| {
        let u = if x < top.0 {
            ((top.0 - x) / (top.0 - left.0), left.1)
        } else {
            ((x - top.0) / (right.0 - top.0), right.1)
        };
        lerp(top.1, u.1, u.0.min(1.0))
    };
    for y in 0..arr.h {
        for x in 0..arr.w {
            if y as f64 > line(x as f64) {
                continue;
            }
            let (dx, dy) = ((x as f64 - red.0) / 178.0, (y as f64 - red.1) / 104.0);
            let d = dx * dx + dy * dy;
            let k = if d < 0.72 {
                0.2
            } else if d < 1.0 {
                0.42
            } else {
                continue;
            };
            let p = arr.px_mut(x, y);
            let grey = 0.3 * p[0] + 0.59 * p[1] + 0.11 * p[2];
            for (v, add) in p.iter_mut().zip([12.0, 10.0, 18.0]) {
                *v = grey * k + add;
            }
        }
    }
    let mut b = Board::over(&[(0.0, 0.0), (359.0, 190.0)], 0.0);
    for (i, &(x, y)) in HEADS.iter().enumerate() {
        let (x, y) = (x + red.0 - 176.0, y + red.1 - 112.0);
        if y + 16.0 > line(x) {
            continue;
        }
        let mut h = b.part((x, y + 2.0), 16.0, 20.0);
        h.disc((x, y), 9.0, [22, 20, 28]);
        h.ellipse((x, y + 14.0), 12.0, 6.0, [22, 20, 28]);
        h.outline([48, 44, 58]);
        b.stamp(&h);
        // they blink, one after the other
        let blinks = (t * 1.7 + 0.37 * i as f64).rem_euclid(5.0) < 0.12;
        let (lx, ly) = (
            ((to.0 - x) / 60.0).clamp(-1.3, 1.3),
            ((to.1 - y) / 80.0).clamp(-1.0, 1.4),
        );
        for side in [-4.0, 4.0] {
            if blinks {
                b.poly_by(
                    &[
                        (x + side - 2.0, y - 1.0),
                        (x + side + 2.0, y - 1.0),
                        (x + side + 2.0, y),
                        (x + side - 2.0, y),
                    ],
                    WHITE,
                    0.0,
                );
            } else {
                b.ellipse((x + side, y - 1.0), 3.0, 3.6, WHITE);
                b.disc((x + side + lx, y - 1.0 + ly), 1.2, INK);
            }
        }
    }
    b.lay(arr);
}

/// Whether the crowd is black: from behind the big cloud on.
pub(super) fn black(d: &Data, t: f64) -> bool {
    d.bang(t).is_some_and(|b| t >= b + STEPS[2] / 30.0)
}

/// How long whoever sat there is behind the fire (seconds).
pub(super) const IN_FIRE: f64 = 0.2;

/// The picture of the bang itself: three hard tones, whoever is not in `lit` black. `red`: its middle.
pub(super) fn bleach(col: [f64; 3], black: bool) -> [f64; 3] {
    let grey = 0.3 * col[0] + 0.59 * col[1] + 0.11 * col[2];
    if black || grey < 26.0 {
        [54.0, 10.0, 22.0]
    } else if grey < 105.0 {
        [255.0, 168.0, 40.0]
    } else {
        [255.0, 250.0, 226.0]
    }
}

/// Somebody black with soot: their ball at `c`, and two white eyes that blink; `k`: how black they still are.
pub(super) fn charred(arr: &mut Img<f32>, c: P2, r: f64, k: f64, t: f64) {
    let (x0, x1) = (
        (c.0 - r).floor().max(0.0) as usize,
        ((c.0 + r).ceil().max(0.0) as usize).min(arr.w - 1),
    );
    let (y0, y1) = (
        (c.1 - r).floor().max(0.0) as usize,
        ((c.1 + r).ceil().max(0.0) as usize).min(arr.h - 1),
    );
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
            // blots, not a veil
            let blot = 0.16 * dmath::sin(0.55 * dx + 1.0) * dmath::sin(0.6 * dy) + 0.5 * dy / r;
            if dx * dx + dy * dy > r * r || blot > 1.3 * k - 0.45 {
                continue;
            }
            for (v, s) in arr.px_mut(x, y).iter_mut().zip([30.0, 26.0, 34.0]) {
                *v += (s - *v) * 0.82;
            }
        }
    }
    if k > 0.45 {
        let mut b = Board::new(c, 20, 14);
        for side in [-6.0, 6.0] {
            if (t * 2.6).rem_euclid(1.0) < 0.16 {
                b.line((side - 3.0, -4.0), (side + 3.0, -4.0), 1.4, WHITE);
            } else {
                b.ellipse((side, -4.0), 4.2, 5.0, WHITE);
                b.disc((side, -3.0), 1.6, INK);
            }
        }
        b.lay(arr);
    }
}

/// What is thrown out: its speed (pixels a beat), what it is, how it turns.
const BITS: [(f64, f64, usize, f64); 10] = [
    (-78.0, -58.0, 0, 200.0),
    (-52.0, -96.0, 1, 140.0),
    (-22.0, -104.0, 0, 80.0),
    (30.0, -112.0, 2, 220.0),
    (60.0, -88.0, 1, 60.0),
    (86.0, -54.0, 0, 300.0),
    (-96.0, -18.0, 3, 0.0),
    (98.0, -8.0, 3, 90.0),
    (-60.0, 6.0, 2, 30.0),
    (64.0, 10.0, 1, 130.0),
];

/// Everything of the corner after the A, `since` seconds later: `red` the red key's place.
pub(super) fn corner(b: &mut Board, red: P2, since: f64, foe: Option<P2>) {
    let (x, y) = red;
    let n = since * 30.0;
    if n < STEPS[1] {
        // one hard star, and whoever is in it is black
        b.poly(&star(red, 132.0, 52.0, 13, 0.1), INK);
        b.poly(&star(red, 126.0, 48.0, 13, 0.1), WHITE);
        b.poly(&star(red, 62.0, 34.0, 9, 0.3), [255, 222, 92]);
        if let Some(c) = foe {
            b.disc(c, 22.0, INK);
        }
        return;
    }
    let tb = since * 2.36;
    if n < STEPS[2] {
        b.poly(&star(red, 122.0, 70.0, 13, 0.2), INK);
        b.poly(&star(red, 117.0, 66.0, 13, 0.2), [255, 126, 34]);
        billow(b, red, 76.0, 9, FIRE, 0.3);
    } else if n < STEPS[3] {
        let u = (n - STEPS[2]) / (STEPS[3] - STEPS[2]);
        billow(b, (x, y - 2.0), 92.0 + 12.0 * u, 12, FIRE2, 0.9 + 0.15 * u);
        billow(b, (x - 3.0, y - 4.0), 60.0 - 10.0 * u, 8, FIRE, 2.0);
    } else if n < STEPS[4] {
        let u = (n - STEPS[3]) / (STEPS[4] - STEPS[3]);
        billow(b, (x, y - 4.0 - 10.0 * u), 100.0 - 4.0 * u, 12, SOOT, 1.2 + 0.4 * u);
        if u < 0.75 {
            billow(b, (x - 4.0, y - 8.0), 52.0 * (1.0 - 0.7 * u), 8, FIRE2, 0.5);
        }
    } else if n < STEPS[5] {
        // round holes eat it up
        let u = (n - STEPS[4]) / (STEPS[5] - STEPS[4]);
        let c = (x, y - 18.0 - 22.0 * u);
        let r = 95.0 + 8.0 * u;
        let mut q = b.sub();
        billow(&mut q, c, r, 12, SOOT, 1.7 + 0.3 * u);
        let holes: Vec<(P2, f64)> = (0..7)
            .map(|i| {
                let a = dmath::TAU * f64::from(i) / 6.0 + 0.4;
                let far = if i == 6 { 0.0 } else { 1.0 };
                let h = r * (0.12 + 0.36 * u + 0.06 * dmath::sin(2.1 * f64::from(i)));
                (
                    (
                        c.0 + far * r * 0.52 * dmath::cos(a),
                        c.1 + far * r * 0.44 * dmath::sin(a),
                    ),
                    h,
                )
            })
            .collect();
        q.keep(|px, py| {
            holes
                .iter()
                .all(|&((hx, hy), h)| (px - hx) * (px - hx) + (py - hy) * (py - hy) > h * h)
        });
        q.outline(SOOT[0]);
        b.stamp(&q);
    }
    for (i, &(vx, vy, kind, w)) in BITS.iter().enumerate() {
        let c = (x + vx * tb, y - 6.0 + vy * tb + 46.0 * tb * tb);
        if c.1 < 330.0 && since < 1.9 {
            bit(b, c, w * tb + 40.0 * i as f64, kind, 1.0);
        }
    }
    if since < 0.5 {
        loose_key(b, (x + 8.0 + 14.0 * tb, y - 10.0 - 215.0 * tb), 20.0 + 190.0 * tb, None);
    }
}

// ------------------------------------------------------------------ the keys of its row come down again

/// The nine keys of a row in the order they come back in.
const BACK: [i64; 9] = [
    keys::C,
    keys::E,
    keys::DS,
    keys::B,
    keys::D,
    keys::FS,
    keys::F,
    keys::CS,
    keys::G,
];
/// Seconds a key lies where it fell before it hops back into its row, and how long that takes.
const LIES: f64 = 0.25;
const HOPS: f64 = 0.38;

/// How high they have been.
const HIGH: f64 = 17.0;

/// The row whose keys the A has thrown up.
pub(super) fn blown_row(d: &Data) -> Option<usize> {
    let r = d.right.as_ref()?;
    let other = 1 - r.row;
    let open = d.open[other].is_some_and(|t| r.boom.is_some_and(|b| t < b.0));
    Some(if open { other } else { r.row })
}

/// For key `key` of that row at `t`: whether it is not there, and how far it is on its way up (units).
pub(super) fn blown(d: &Data, key: i64, t: f64) -> (bool, f64) {
    let Some((r, (tb, _))) = d.right.as_ref().and_then(|r| r.boom.map(|b| (r, b))) else {
        return (false, 0.0);
    };
    // from the corner on, one after the other
    let up = t - tb - 0.03 - 0.02 * keys::along(key);
    let i = BACK.iter().position(|k| *k == key).unwrap_or(0);
    // (a fight that ends before they are all down gives the rest back at once)
    let back = r.planks.get(i).map_or(r.end, |p| p.t1 + LIES + HOPS);
    if up < 0.0 || t >= back {
        (false, 0.0)
    } else if up < 0.3 {
        (false, 60.0 * up * up + 6.0 * up)
    } else {
        (true, 0.0)
    }
}

/// The planks that are to be seen at `t`: which.
pub(super) fn planks(d: &Data, t: f64) -> Vec<usize> {
    let Some(r) = &d.right else { return Vec::new() };
    (0..r.planks.len())
        .filter(|&i| t >= r.planks[i].t0 && t < r.planks[i].t1 + LIES + HOPS)
        .collect()
}

/// Where plank `i` is and how high.
pub(super) fn plank_at(d: &Data, i: usize, t: f64) -> (W2, f64) {
    let Some(p) = d.right.as_ref().and_then(|r| r.planks.get(i)) else {
        return ([0.0; 2], 0.0);
    };
    if t < p.t1 {
        let u = (t - p.t0) / (p.t1 - p.t0).max(1e-6);
        return (p.at, 0.15 + HIGH * (1.0 - u * u));
    }
    let u = ((t - p.t1 - LIES) / HOPS).clamp(0.0, 1.0);
    let home = keys::place(
        super::rows::A,
        blown_row(d).unwrap_or(0),
        keys::along(BACK[i.min(8)]),
        0.5,
    );
    let q = lerp2((p.at[0], p.at[1]), (home[0], home[1]), u);
    let bounce = 0.5 * hill(p.t1, p.t1 + LIES, t);
    ([q.0, q.1], 0.15 + bounce + 2.0 * hill(0.0, 1.0, u))
}

/// Draws one: a key as big as a ball, flat on the floor once it has landed.
pub(super) fn plank(arr: &mut Img<f32>, cam: &Cam, d: &Data, i: usize, t: f64) {
    let Some(p) = d.right.as_ref().and_then(|r| r.planks.get(i)).copied() else {
        return;
    };
    let (q, up) = plank_at(d, i, t);
    let black = keys::black(BACK[i.min(8)]);
    let near = 1.0 - (up / HIGH).min(1.0);
    aim(arr, cam, &p, t);
    shadow(arr, cam, q, 8.0 + 14.0 * near, 3.5 + 6.0 * near, 0.18 + 0.24 * near);
    let c = px(cam, q, up + 0.1);
    if c.1 < -40.0 {
        return;
    }
    let (w, l) = if black { (7.0, 19.0) } else { (11.0, 27.0) };
    let cols = if black {
        [[44, 46, 72], [112, 124, 176], INK]
    } else {
        [IV[0], WHITE, IV[2]]
    };
    let turns = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
    let deg = if t < p.t1 {
        // (it lands across the picture)
        60.0 + turns * 620.0 * (p.t1 - t)
    } else {
        60.0 + turns * 360.0 * ss(p.t1 + LIES, p.t1 + LIES + HOPS, t)
    };
    let s = 1.25;
    let shape = turned(
        &[(-w * s, -l * s), (w * s, -l * s), (w * s, l * s), (-w * s, l * s)],
        deg,
        (0.0, 0.0),
    );
    let mut b = Board::over(&placed(&shape, c, 1.0), 10.0);
    let low: Vec<P2> = placed(&shape, (c.0, c.1 + 6.0), 1.0);
    b.poly(&low, cols[2]);
    b.bevel(&placed(&shape, c, 1.0), cols, 3.0);
    b.outline(INK);
    b.lay(arr);
    let since = t - p.t1;
    if (0.0..0.1).contains(&since) {
        bang(arr, px(cam, p.at, 0.3), if p.meant { 32.0 } else { 20.0 }, 8);
    }
}

/// A ring on the floor where one comes down.
fn aim(arr: &mut Img<f32>, cam: &Cam, p: &Plank, t: f64) {
    if t >= p.t1 {
        return;
    }
    let u = (t - p.t0) / (p.t1 - p.t0).max(1e-6);
    let col = if p.meant { RED[0] } else { WHITE };
    let c = px(cam, p.at, 0.02);
    let r = 30.0 - 8.0 * u;
    let mut b = Board::over(&[(c.0 - r, c.1 - r), (c.0 + r, c.1 + r)], 4.0);
    for i in 0..24 {
        if i % 3 == 2 {
            continue;
        }
        let a = |i: f64| {
            let a = 2.0 * PI * i / 24.0 + 1.2 * t;
            (c.0 + r * dmath::cos(a), c.1 + 0.62 * r * dmath::sin(a))
        };
        b.line(
            a(f64::from(i)),
            a(f64::from(i) + 1.0),
            if p.meant { 2.4 } else { 1.4 },
            col,
        );
    }
    b.outline(INK);
    b.lay_thin(arr, 0.5 + 0.5 * u);
}
