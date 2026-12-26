//! The VS card: the Artist's own half has one wet stroke across it, and its brush paints a moustache on the enemy's ball.
//! (The loser gets the same one at the end.)

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::{Img, RgbF};
use bf_picture::title::Sticker;
use bf_picture::title::layout::{self, Layout};

use super::finale::moustache;
use super::kit::{P2, edge, fill, lerp, line, mix, oval, put, rnd, ss};
use super::paint::INK;

const PINK: V3 = [255.0, 64.0, 150.0];
const SKY: V3 = [20.0, 190.0, 255.0];
const YELLOW: V3 = [255.0, 206.0, 40.0];
const BLACK: V3 = [44.0, 30.0, 66.0];

/// Its half of the card: a wet pink stroke along the divider, dripping, and a few drops of the other paints.
pub(super) fn panel(base: &mut RgbF) {
    let (side, dd) = (layout::side(), layout::dd());
    // (along the divider from its middle; both halves are drawn, each is seen on its own side)
    let mid = [0.5 * W as f64, 0.5 * H as f64];
    let mut arr = Img::<f32>::new(W, H, 3);
    for (a, b) in arr.data.iter_mut().zip(&base.data) {
        *a = *b as f32;
    }
    // specks, away from the stroke
    for i in 0..46 {
        let q = (W as f64 * rnd(71, i), 40.0 + (H as f64 - 80.0) * rnd(72, i));
        let d = side.px(q.0 as usize, q.1 as usize)[0].abs();
        if d < 16.0 || (44.0..126.0).contains(&d) {
            continue;
        }
        let r = 2.0 + 6.0 * rnd(73, i) * rnd(74, i);
        let col = [SKY, YELLOW, PINK][i as usize % 3];
        oval(&mut arr, q, r + 1.6, r + 1.6, INK, 1.0);
        oval(&mut arr, q, r, r, col, 1.0);
    }
    for own in [1.0, -1.0] {
        let place = |a: f64, d: f64| -> P2 {
            // a along, d away from the divider
            let n = layout::normal();
            let here = (layout::DA[0] - mid[0]) * n[0] + (layout::DA[1] - mid[1]) * n[1];
            (
                mid[0] + a * own * dd[0] + (here + own * d) * n[0],
                mid[1] + a * own * dd[1] + (here + own * d) * n[1],
            )
        };
        // the stroke's drips
        for i in 0..6 {
            let a = -130.0 + 40.0 * i as f64 + 14.0 * rnd(81, i);
            let q = place(a, 62.0 + 10.0 * rnd(82, i));
            let long = 26.0 + 34.0 * rnd(83, i);
            let to = (q.0, q.1 + long);
            for (g, col) in [(2.0, INK), (0.0, PINK)] {
                line(&mut arr, q, to, 7.0 + 2.0 * g, col, 1.0);
                oval(&mut arr, to, 4.6 + g, 5.6 + g, col, 1.0);
            }
        }
    }
    for y in 0..H {
        for x in 0..W {
            let s = side.px(x, y)[0];
            let own = if s > 0.0 { 1.0 } else { -1.0 };
            let a = ((x as f64 - mid[0]) * dd[0] + (y as f64 - mid[1]) * dd[1]) * own;
            let d = s.abs();
            // its middle, half its width, its two ends: a blob, and bristles running dry
            let c = 84.0 + 8.0 * dmath::sin(a / 58.0) + 3.0 * dmath::sin(a / 21.0);
            let w = 27.0 + 2.5 * dmath::sin(a / 17.0 + 1.0);
            let o = (d - c) / w;
            let lane = ((o + 1.0) * 6.0).floor();
            let last = 172.0 - 62.0 * rnd(91, lane.max(0.0) as u64);
            let dist = |g: f64| -> bool {
                let blob = dmath::hypot((a + 158.0) / 40.0, (d - 82.0) / 37.0) < 1.0 + g / 38.0 && (a + 158.0) < 40.0;
                blob || (o.abs() < 1.0 + g / w && a > -160.0 && a < last + g)
            };
            if !dist(2.4) {
                continue;
            }
            let col = if !dist(0.0) {
                INK
            } else if (0.66..0.8).contains(&(o * own)) && a < last - 26.0 {
                mix(PINK, [255.0; 3], 0.6)
            } else if (o * 6.0 - (o * 6.0).round()).abs() < 0.09
                && rnd(92, (a / 34.0).floor().abs() as u64 * 13 + lane.max(0.0) as u64) > 0.35
            {
                PINK.map(|v| 0.78 * v)
            } else if o * own < -0.82 {
                PINK.map(|v| 0.74 * v)
            } else {
                PINK
            };
            put(&mut arr, x as i64, y as i64, col, 1.0);
        }
    }
    for (a, b) in arr.data.iter().zip(&mut base.data) {
        *b = f64::from(*a);
    }
}

/// The brush, big and flat, its tips at `tip`, its handle going off along `th`, `k` times its size.
fn brush(arr: &mut Img<f32>, tip: P2, th: f64, k: f64) {
    let (co, si) = (dmath::cos(th), dmath::sin(th));
    let at = |r: f64, n: f64| -> P2 { (tip.0 + (r * co - n * si) * k, tip.1 + (r * si + n * co) * k) };
    // the slide's tubes
    for n in [-9.0, 9.0] {
        for (w, col) in [(9.0, INK), (6.0, [232.0, 236.0, 246.0]), (2.0, [255.0; 3])] {
            line(arr, at(80.0, n), at(130.0, n), w * k, col, 1.0);
        }
        for (w, col) in [(13.0, INK), (9.5, [250.0, 196.0, 62.0]), (3.0, [255.0, 236.0, 150.0])] {
            line(arr, at(112.0, n), at(330.0, n), w * k, col, 1.0);
        }
    }
    let ferrule = [at(52.0, -25.0), at(84.0, -13.0), at(84.0, 13.0), at(52.0, 25.0)];
    let band = [at(40.0, -27.0), at(53.0, -25.5), at(53.0, 25.5), at(40.0, 27.0)];
    let head = [
        at(0.0, -7.0),
        at(9.0, -20.0),
        at(24.0, -29.0),
        at(41.0, -27.0),
        at(41.0, 27.0),
        at(24.0, 29.0),
        at(9.0, 20.0),
        at(0.0, 7.0),
        at(-4.0, 0.0),
    ];
    for (p, col) in [
        (&ferrule[..], [236.0, 240.0, 252.0]),
        (&band[..], [120.0, 74.0, 46.0]),
        (&head[..], BLACK),
    ] {
        edge(arr, p, 4.0, INK, 1.0);
        fill(arr, p, col, 1.0);
    }
    for n in [-16.0, -5.0, 6.0, 17.0] {
        line(arr, at(12.0, 0.7 * n), at(38.0, n), 2.0 * k, [92.0, 70.0, 128.0], 1.0);
    }
    line(arr, at(58.0, -14.0), at(80.0, -8.0), 4.0 * k, [255.0; 3], 1.0);
}

/// Pictures a second, how many, and which of them begin and end the painting.
const FPS: f64 = 30.0;
const PICS: usize = 11;
const DRAWS: (f64, f64) = (2.0, 8.0);
/// Half a picture's size.
const HALF: usize = W / 2;

/// The brush and the moustache on the enemy's ball.
pub(super) fn sticker(own: usize, card: &Layout) -> Sticker {
    let foe = 1 - own;
    let ball = card.balls[foe];
    // the brush comes from the edge of the card that is nearer
    let th = if ball.cx > 0.5 * W as f64 { -0.62 } else { PI + 0.62 };
    let empty = [1.0f32, 254.0, 3.0];
    let pics = (0..PICS)
        .map(|i| {
            let mut arr = Img::<f32>::new(W, H, 3);
            for p in arr.data.as_chunks_mut::<3>().0 {
                *p = empty;
            }
            let c = (HALF as f64, HALF as f64);
            let r = 0.72 * ball.r;
            let i = i as f64;
            let u = ((i - DRAWS.0 + 1.0) / (DRAWS.1 - DRAWS.0)).clamp(0.0, 1.0);
            let m = (c.0, c.1 + 0.12 * ball.r);
            moustache(&mut arr, m, r, u);
            // over the left half, then the right one; before and after, off to its side
            let v = (2.0 * u).fract();
            let x = if u < 0.5 { lerp(0.0, -0.8, v) } else { lerp(0.0, 0.8, v) };
            let on = (m.0 + x * r, m.1 + 0.18 * r * dmath::sin(TAU * v) - 4.0);
            let off = |far: f64| (c.0 + far * dmath::cos(th), c.1 + far * dmath::sin(th));
            let near = off(0.96 * ball.r);
            let tip = if i < DRAWS.0 {
                let k = ss(-1.0, DRAWS.0, i);
                let a = off(2.6 * ball.r);
                (lerp(a.0, on.0, k), lerp(a.1, on.1, k))
            } else {
                let k = ss(DRAWS.1 - 0.5, DRAWS.1 + 1.5, i);
                (lerp(on.0, near.0, k), lerp(on.1, near.1, k))
            };
            brush(&mut arr, tip, th, 0.92);
            let mut out = Img::<u8>::new(2 * HALF, 2 * HALF, 4);
            // (the kit draws on a whole frame; the picture is its top)
            for (a, b) in arr.data.as_chunks::<3>().0.iter().zip(out.data.as_chunks_mut::<4>().0) {
                if *a != empty {
                    for (d, &s) in b.iter_mut().zip(a) {
                        *d = s as u8;
                    }
                    b[3] = 255;
                }
            }
            out
        })
        .collect();
    Sticker {
        ball: foe,
        from: 0.12,
        fps: FPS,
        pics,
    }
}
