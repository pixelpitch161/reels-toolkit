//! Its half of the VS card. It lies coiled round its big ball, its tongue out; the panel behind it is the skin of something
//! much bigger, and in the dark there ten pairs of yellow eyes open one after the other.

use bf_core::dmath::{self as dm, TAU};
use bf_picture::config::{H, W};
use bf_picture::img::{Img, RgbF};

use super::body::{self, Key, Node, Paint};
use super::canvas::{Canvas, whole};
use super::head::{self, Head, Jaw, Lips, Pose, Small};
use super::props;
use super::spine::P2;

/// How many pictures the panel loops through (15 a second), and the one that stands for all of them.
pub(in crate::fighters::ophicleide) const FRAMES: usize = 45;
const STILL: usize = 32;

/// Draws one pair of the eyes: the canvas, how big its pixels are, where, how far open, which pair.
type Draws<'a> = &'a mut dyn FnMut(&mut Canvas, i32, (i32, i32), u8, usize);

/// The eyes: where, how big, the picture they open in. The first five are on the top left half, where the name and the ball
/// leave room, the others on the bottom right one.
const EYES: [(i32, i32, i32, usize); 20] = [
    (64, 36, 2, 1),
    (186, 54, 1, 7),
    (292, 30, 2, 4),
    (20, 122, 1, 14),
    (338, 92, 1, 11),
    (196, 176, 1, 9),
    (262, 172, 2, 16),
    (28, 318, 2, 6),
    (92, 338, 1, 12),
    (24, 402, 1, 18),
    (300, 602, 2, 1),
    (180, 590, 1, 7),
    (70, 612, 2, 4),
    (338, 530, 1, 14),
    (22, 548, 1, 11),
    (164, 466, 1, 9),
    (104, 540, 2, 16),
    (330, 300, 2, 6),
    (262, 318, 1, 12),
    (340, 238, 1, 18),
];

/// How far a pair of eyes is open in picture `i` when it opens in picture `from`: 0 to 2.
fn open(i: usize, from: usize) -> u8 {
    if i < from || i + 2 >= FRAMES {
        return 0;
    }
    let since = i - from;
    // it blinks once
    let blink = 11 + from % 5;
    if since == 0 || (blink..blink + 2).contains(&since) {
        1
    } else {
        2
    }
}

/// Picture `i` of [`FRAMES`] of the panel, on its plain colour.
pub(in crate::fighters::ophicleide) fn panel(base: &mut RgbF, i: usize) {
    // the scales
    let (w, h) = (34.0, 22.0);
    for y in 0..base.h {
        for x in 0..base.w {
            let (a, b) = (x as f64 / w + y as f64 / h, x as f64 / w - y as f64 / h);
            let (u, v) = (a - a.floor(), b - b.floor());
            // (its upper corner is lit, its lower edges lie in the shadow of the next ones)
            let edge = u > 0.9 || v < 0.1;
            let lit = (1.0 - u) * v;
            let less = if edge { 0.34 } else { 0.50 + 0.30 * lit };
            // big dark bands run across it, as on ours
            let band = dm::sin(TAU * (0.35 * x as f64 + y as f64) / 210.0) + 0.35 * dm::sin(TAU * x as f64 / 90.0);
            let less = if band > 0.55 { 0.62 * less } else { less };
            for c in base.px_mut(x, y) {
                *c *= less;
            }
        }
    }
    let heads = |f: Draws<'_>| {
        let mut c = [Canvas::screen(), Canvas::screen()];
        for (n, &(x, y, k, from)) in EYES.iter().enumerate() {
            f(&mut c[(k - 1) as usize], k, (x / k, y / k), open(i, from), n);
        }
        c
    };
    // whose eyes they are is only just to be seen
    let dim = heads(&mut |c, _, (x, y), open, n| {
        if open > 0 {
            let small = Small {
                lid: 3,
                tongue: false,
                mirror: n % 2 == 1,
                ..Small::default()
            };
            head::small_head(c, (x, y - 12), &small);
        }
    });
    let lit = heads(&mut |c, _, at, open, _| props::night_eyes(c, at, open));
    for (layer, much) in [(dim, 0.16), (lit, 1.0)] {
        for (c, k) in layer.iter().zip(1..) {
            c.each(|x, y, col, _| {
                for (dx, dy) in (0..k).flat_map(|b| (0..k).map(move |a| (a, b))) {
                    let (x, y) = (x * k + dx, y * k + dy);
                    if (0..W as i32).contains(&x) && (0..H as i32).contains(&y) {
                        for (v, c) in base.px_mut(x as usize, y as usize).iter_mut().zip(col) {
                            *v += (f64::from(c) - *v) * much;
                        }
                    }
                }
            });
        }
    }
}

/// The panel standing still.
pub(in crate::fighters::ophicleide) fn still(base: &mut RgbF) {
    panel(base, STILL);
}

/// The snake round a ball of radius `r` on side `side` of the card: what of it is behind the ball, and what in front.
pub(in crate::fighters::ophicleide) fn worn(side: usize, r: f64) -> [Img<u8>; 2] {
    let half = whole(3.2 * r);
    let to = if side == 0 { 1.0 } else { -1.0 };
    let thick = 0.2 * r;
    // round it once and a half, tilted a little, and up on the side of the enemy
    let (rx, ry) = (1.17 * r, 0.46 * r);
    let (from, turns) = (0.15 * TAU, 1.35 * TAU);
    let steps = 40;
    let mut line: Vec<(P2, bool)> = (0..=steps)
        .map(|i| {
            let u = f64::from(i) / f64::from(steps);
            let a = from - turns + turns * u;
            let (c, s) = (dm::cos(a), dm::sin(a));
            let grown = 1.0 - 0.13 * (1.0 - u);
            let x = to * rx * grown * c;
            let y = 0.34 * r - 0.30 * r * (1.0 - u) + ry * grown * s - 0.10 * x * to;
            ((x, y), s < -0.12)
        })
        .collect();
    let pose = if side == 0 {
        Pose::AT_US
    } else {
        Pose {
            mirror: true,
            ..Pose::AT_US
        }
    };
    let joint = (to * 1.62 * r, -0.62 * r);
    for (x, y) in [
        (1.36, 0.16),
        (1.40, -0.24),
        (1.26, -0.62),
        (1.24, -0.96),
        (1.44, -1.12),
        (1.60, -0.94),
    ] {
        line.push(((to * x * r, y * r), false));
    }
    line.push((joint, false));
    let at = |(x, y): P2| (x + f64::from(half), y + f64::from(half));
    let n = line.len() as f64;
    let path: Vec<Node> = line
        .iter()
        .enumerate()
        .map(|(i, &(p, _))| {
            let (x, y) = at(p);
            // a thin tail, a strong body, a neck
            let u = i as f64 / n;
            let k = (0.45 + 5.0 * u).min(1.0) * (1.0 - 0.22 * ((u - 0.8) / 0.2).max(0.0));
            Node::new(x, y, 0.0, thick * k)
        })
        .collect();
    // which stretches of it are behind the ball
    let mut arc = 0.0;
    let mut back: Vec<(f64, f64)> = Vec::new();
    for i in 1..path.len() {
        let long = dm::hypot(path[i].x - path[i - 1].x, path[i].y - path[i - 1].y);
        if line[i].1 && line[i - 1].1 {
            back.push((arc, arc + long));
        }
        arc += long;
    }
    let more = body::length(&path) / arc.max(1.0);
    back.iter_mut().for_each(|q| *q = (q.0 * more, q.1 * more));
    let n = 2 * half + 1;
    let mut c = Canvas::new(0, 0, n, n);
    let (keys, band) = body::fit_keys(body::length(&path), 11);
    let tube = body::snake(
        &mut c,
        &path,
        &vec![Key::Shut; keys],
        &Paint {
            band,
            behind: &back,
            ..Paint::default()
        },
    );
    let mut face = Canvas::new(0, 0, n, n);
    head::head(
        &mut face,
        tube.slices.head().0,
        &Head {
            pose,
            jaw: Jaw::Shut,
            lid: 1,
            lips: Lips::Smile,
            tongue: true,
            ..Head::default()
        },
    );
    let layer = |front: bool| {
        let mut img = Img::<u8>::new(n as usize, n as usize, 4);
        for y in 0..n {
            for x in 0..n {
                let hidden = tube
                    .arc(x, y)
                    .is_some_and(|a| back.iter().any(|q| (q.0..=q.1).contains(&a)));
                let body = c.get(x, y).filter(|_| hidden != front);
                if let Some([r, g, b]) = face.get(x, y).filter(|_| front).or(body) {
                    img.px_mut(x as usize, y as usize).copy_from_slice(&[r, g, b, 255]);
                }
            }
        }
        img
    };
    [layer(false), layer(true)]
}
