//! The VS card: he has put posters up all over his wooden panel. LOST, a picture of his pick, REWARD: ONE SOCK, and slips to
//! tear off at the bottom, of which somebody has taken one.

use bf_picture::config::{H, W};
use bf_picture::img::{Img, RgbF};
use bf_picture::title::layout;

use super::kit::{self, OUT, P2};
use bf_picture::camera::V3;

const PAPER: V3 = [248.0, 240.0, 218.0];
const INK: V3 = [58.0, 40.0, 44.0];
/// His pick: there is no other red one in the fight.
const RED: V3 = [232.0, 44.0, 44.0];
/// How big one is.
const SIZE: (i64, i64) = (80, 104);
/// Where the slips begin.
const SLIPS: i64 = 90;
/// Where they hang (their upper left corners) on the upper left panel and on the lower right one: the last lies on top.
const SPOTS: [&[(i64, i64)]; 2] = [
    &[(20, -46), (118, -62), (298, 18), (212, 1)],
    &[(8, 562), (276, 518), (186, 546), (96, 514)],
];

/// The posters on the panel of `side`, and where they are.
pub(in super::super) fn posters(side: usize) -> (RgbF, Img<f64>) {
    let mut pic: Img<f32> = Img::new(W, H, 3);
    let mut on: Img<f64> = Img::new(W, H, 1);
    for (n, &at) in SPOTS[side.min(1)].iter().enumerate() {
        poster(&mut pic, &mut on, at, n);
    }
    // nothing of his hangs over the divider
    let sd = layout::side();
    let mine = if side == 0 { 1.0 } else { -1.0 };
    let mut out: RgbF = Img::new(W, H, 3);
    for y in 0..H {
        for x in 0..W {
            if sd.px(x, y)[0] * mine < 3.0 {
                on.px_mut(x, y)[0] = 0.0;
            }
            for (o, v) in out.px_mut(x, y).iter_mut().zip(pic.px(x, y)) {
                *o = f64::from(*v);
            }
        }
    }
    (out, on)
}

/// The `n`th poster, its upper left corner at `at`.
fn poster(pic: &mut Img<f32>, on: &mut Img<f64>, at: (i64, i64), n: usize) {
    let (w, h) = SIZE;
    let mut dot = |x: i64, y: i64, c: V3, a: f64| {
        if (0..W as i64).contains(&x) && (0..H as i64).contains(&y) {
            let (x, y) = (x as usize, y as usize);
            for (o, v) in pic.px_mut(x, y).iter_mut().zip(c) {
                *o = v as f32;
            }
            let o = on.px_mut(x, y);
            o[0] = o[0].max(a);
        }
    };
    // (one slip is gone, another hangs askew)
    let gone = (n as i64 * 3 + 2) % 8;
    let paper = |x: i64, y: i64| {
        let slip = x * 8 / w;
        (0..w).contains(&x) && (0..h).contains(&y) && (y < SLIPS || slip != gone)
    };
    for y in -1..=h + 3 {
        for x in -1..=w + 3 {
            let (px, py) = (at.0 + x, at.1 + y);
            if paper(x, y) {
                let slit = y >= SLIPS && x % (w / 8) == 0;
                let fold = x == w / 2 || y == 40;
                let c = if slit || y == SLIPS && x % 3 != 0 {
                    PAPER.map(|v| v * 0.62)
                } else if fold {
                    PAPER.map(|v| v * 0.93)
                } else if x < 1 || y < 1 {
                    [255.0, 252.0, 240.0]
                } else {
                    PAPER
                };
                dot(px, py, c, 1.0);
            } else if (-1..=1).any(|i| (-1..=1).any(|j| paper(x + i, y + j))) {
                dot(px, py, OUT, 1.0);
            } else if paper(x - 3, y - 3) {
                dot(px, py, [40.0, 22.0, 20.0], 0.45);
            }
        }
    }
    let o = |x: f64, y: f64| -> P2 { (at.0 as f64 + x, at.1 as f64 + y) };
    let mid = |s: &str, sc: f64| ((w as f64 - kit::text_w(s, sc)) / 2.0).round();
    kit::print(pic, "LOST", o(mid("LOST", 3.0), 7.0), 3.0, INK, 1.0);
    for (s, y) in [("REWARD:", 69.0), ("ONE SOCK", 79.0)] {
        kit::print(pic, s, o(mid(s, 1.0), y), 1.0, INK, 1.0);
    }
    kit::pick_px(o(w as f64 / 2.0, 49.0), 1.75, 32.0, RED, true, |x, y, c| {
        if (0..W as i64).contains(&x) && (0..H as i64).contains(&y) {
            for (o, v) in pic.px_mut(x as usize, y as usize).iter_mut().zip(c) {
                *o = v as f32;
            }
        }
    });
    // two tacks
    for x in [5.0, w as f64 - 6.0] {
        let (cx, cy) = o(x, 4.0);
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let (x, y) = (cx as i64 + dx, cy as i64 + dy);
            if (0..W as i64).contains(&x) && (0..H as i64).contains(&y) {
                let c = if dx + dy == 0 {
                    [250.0f32; 3]
                } else {
                    [150.0, 154.0, 168.0]
                };
                pic.px_mut(x as usize, y as usize).copy_from_slice(&c);
            }
        }
    }
}
