//! The tug on the VS card: night, a flat sea, the fog on the horizon with its lights, and the tow rope that goes into it. The card's
//! big ball wears the tug itself ([`worn`]): its bow looks into the card, the tyre up front. No ship to be seen.

use bf_picture::img::{Img, RgbF};
use bf_picture::title::layout::{self, Layout};

use super::canvas::{Canvas, P2, Rgb};
use super::fog::{self, Bank, Lights};
use super::rope;
use super::tug::Tug;
use super::water;

/// The tug's scale for a card's ball of one pixel radius: its ball sits a little bigger in it than in the ring.
const BOAT: f64 = 2.05 / 56.0;
/// The sea near the horizon and the night over it: how far from the horizon each tone begins (pixels, up is less), and the tone.
const BANDS: [(f64, Rgb); 8] = [
    (-999.0, [10, 22, 38]),
    (-150.0, [14, 32, 50]),
    (-92.0, [18, 44, 62]),
    (-44.0, [24, 58, 76]),
    (0.0, [44, 134, 142]),
    (9.0, [28, 108, 120]),
    (27.0, [22, 90, 104]),
    (54.0, SEA),
];
const SEA: Rgb = [17, 72, 88];
const SWELL: Rgb = [66, 142, 150];

/// The tug that a ball of radius `r` at `c` wears on panel `side` (0 the left).
fn tug(side: usize, c: P2, r: f64) -> Tug {
    // toward us and into the card
    let way = if side == 0 { 0.82 } else { std::f64::consts::PI - 0.82 };
    let mut t = Tug {
        at: c,
        s: BOAT * r,
        th: way - std::f64::consts::FRAC_PI_4,
        lights: true,
        ..Tug::default()
    };
    let ball = t.places().ball;
    t.at = (2.0 * c.0 - ball.0, 2.0 * c.1 - ball.1);
    t
}

/// Dashes of swell on the open sea, from the line `top` down.
fn swell(cv: &mut Canvas, top: i32) {
    for (i, y) in (0..cv.h).step_by(17).enumerate() {
        for j in 0..5_i32 {
            let i = i as i32;
            let (x, long) = (j * 90 + (i * 53) % 90 - 40, 16 + (i * 31 + j * 47) % 23);
            for px in x..x + long {
                for py in (y..y + 2).filter(|y| *y >= top) {
                    cv.put(px, py, SWELL);
                }
            }
        }
    }
}

/// The open sea, for the panel's own wall: it drifts along under the boat.
pub(super) fn wall(base: &mut RgbF) {
    let mut cv = Canvas::new(0, 0, base.w as i32, base.h as i32);
    cv.poly(
        &[
            (-1.0, -1.0),
            (f64::from(cv.w) + 1.0, -1.0),
            (f64::from(cv.w) + 1.0, f64::from(cv.h) + 1.0),
            (-1.0, f64::from(cv.h) + 1.0),
        ],
        SEA,
    );
    swell(&mut cv, 0);
    cv.each(|x, y, c| base.px_mut(x as usize, y as usize).copy_from_slice(&c.map(f64::from)));
}

/// What stays put on panel `side`: the night, the horizon, the fog with its lights and the rope into it. A picture over the whole
/// card and its opacity.
pub(super) fn deco(side: usize, card: &Layout) -> (RgbF, Img<f64>) {
    let b = card.balls[side];
    let k = if side == 0 { 1.0 } else { -1.0 };
    // (the fog's pale edge lies between the name and the ball)
    let post = (b.cx - 2.0 * k, b.cy - 32.0);
    let horizon = post.1 - 18.0;
    let mut cv = Canvas::screen();
    for y in 0..cv.h {
        let d = f64::from(y) - horizon;
        if d < BANDS[BANDS.len() - 1].0
            && let Some(band) = BANDS.iter().rev().find(|b| d >= b.0)
        {
            for x in 0..cv.w {
                cv.put(x, y, band.1);
            }
        }
    }
    let mut front = Canvas::screen();
    let bank = Bank {
        lights: Lights::Steps(4.0),
        ..Bank::default()
    };
    fog::bank(&mut cv, &mut front, post, &bank);
    cv.stamp(&front);
    // the rope comes out of a puff between the two side lights
    let end = (post.0, post.1 - fog::SIDE_UP + 14.0);
    let stern = tug(side, (b.cx, b.cy), b.r).places().stern;
    rope::rope(&mut cv, &rope::hang(stern, end, 7.0), 6.0);
    let puffs = [
        ((end.0 - 6.0 * k, end.1 + 4.0), 6.0),
        ((end.0 + 2.0 * k, end.1), 7.0),
        ((end.0 + 10.0 * k, end.1 + 3.0), 5.0),
    ];
    fog::cloud(&mut cv, &puffs, fog::BANK, [1.0, 2.0], super::INK);
    let (w, h) = (cv.w as usize, cv.h as usize);
    let (mut pic, mut op) = (RgbF::new(w, h, 3), Img::<f64>::new(w, h, 1));
    cv.each(|x, y, c| {
        let (x, y) = (x as usize, y as usize);
        if (layout::side().px(x, y)[0] > 0.0) == (side == 0) {
            pic.px_mut(x, y).copy_from_slice(&c.map(f64::from));
            op.px_mut(x, y)[0] = 1.0;
        }
    });
    (pic, op)
}

/// What the card's big ball of radius `r` wears on panel `side`: the tug and its bow wave behind the ball, the tug before it (square
/// pictures with the ball's middle in their middle).
pub(super) fn worn(side: usize, r: f64) -> [Img<u8>; 2] {
    let half = (3.0 * r).ceil() as i32;
    let c = (f64::from(half), f64::from(half));
    let n = 2 * half + 1;
    let t = tug(side, c, r);
    let d = t.draw();
    let mut back = Canvas::new(0, 0, n, n);
    water::bow_wave(&mut back, t.at, t.th, t.s, 0.8);
    back.stamp(&d.back);
    let mut front = Canvas::new(0, 0, n, n);
    front.stamp(&d.front);
    [back, front].map(|cv| {
        let mut img = Img::<u8>::new(n as usize, n as usize, 4);
        cv.each(|x, y, [r, g, b]| img.px_mut(x as usize, y as usize).copy_from_slice(&[r, g, b, 255]));
        img
    })
}
