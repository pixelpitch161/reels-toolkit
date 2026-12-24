//! Its panel on the VS card: its teeth lie along the crack as one long keyboard, and the last one, beside the VS, is the
//! bomb. On beat 3 a foot trembles over it, on beat 4 it comes down: that is when the card breaks. Nothing here may read
//! the fight: the app draws the card before there is one.

use bf_picture::img::{Img, RgbF};
use bf_picture::title::layout::{self, Layout};

use super::board::*;
use super::body::{self, Flame, Look};
use super::grand::big_flame;
use super::rows::dynamite_on;

/// How many pictures there are, at the card's 15 a second: more than the card ever shows.
pub(super) const PICTURES: usize = 34;
/// The same for what its big ball wears, whose last one stays.
pub(super) const FACES: usize = 24;
/// The pictures on which the VS slams (beat 2), the foot is up (beat 3) and comes down (beat 4).
const VS: usize = 6;
const UP: usize = 13;
const DOWN: usize = 19;

/// Along the crack, from its lower left end up; and across it, up and to the left.
const CO: f64 = 0.768_221_279_597_375_9;
const SI: f64 = 0.640_184_399_664_479_9;
/// The red key's middle along the crack, for its own ball at the top left and at the bottom right.
const REDS: [f64; 2] = [362.0, 88.0];
/// Where the bundle's foot is.
const BUNDLES: [P2; 2] = [(328.0, 196.0), (24.0, 506.0)];
/// A tooth's width along the crack.
const WIDE: f64 = 40.0;
const TEETH: usize = 11;
/// Counted from the red key: whether a black one is between tooth i and the next one.
const BLACKS: [bool; 7] = [true, false, true, true, false, true, true];

const BASE: Rgb = [34, 66, 168];
const STRIP: Rgb = [52, 94, 204];
const STRIP_BLACK: Rgb = [24, 44, 122];
const STRIP_RED: Rgb = [150, 34, 78];
const SHINES: [(f64, f64, Rgb); 2] = [(60.0, 44.0, [72, 122, 226]), (122.0, 12.0, [128, 178, 250])];

/// The picture's point `t` pixels along the crack and `n` across it.
fn at(t: f64, n: f64) -> P2 {
    (t * CO - n * SI, 470.0 - t * SI - n * CO)
}

fn quad(b: &mut Board, t: [f64; 2], n: [f64; 2], col: Rgb) {
    let p = [at(t[0], n[0]), at(t[1], n[0]), at(t[1], n[1]), at(t[0], n[1])];
    b.poly_by(&p, col, 0.2);
}

/// Blue lacquer with its two shines and, tone on tone, strips of keys that slide along the crack.
fn wallpaper(side: usize, slide: f64) -> Board {
    let mut b = Board::all_over();
    let up = side == 0;
    let across = |a: f64, z: f64| if up { [a, z] } else { [-z, -a] };
    quad(&mut b, [-300.0, 800.0], across(0.0, 700.0), BASE);
    for a in [110.0, 226.0, 342.0, 458.0] {
        let n = across(a, a + 46.0);
        for i in -12..30 {
            let t = f64::from(i) * 24.0 + slide.rem_euclid(216.0);
            quad(
                &mut b,
                [t + 1.0, t + 23.0],
                n,
                if i % 9 == 0 { STRIP_RED } else { STRIP },
            );
        }
        for i in (-12..30).filter(|i| ![2, 6].contains(&(i % 7_i32).rem_euclid(7))) {
            let t = f64::from(i) * 24.0 + slide.rem_euclid(216.0);
            quad(&mut b, [t + 17.0, t + 31.0], [n[0] + 19.0, n[1]], STRIP_BLACK);
        }
    }
    // the lacquer's shine cuts hard through all of it
    for (x, w, col) in SHINES {
        let mut m = b.sub();
        m.poly(
            &[
                (x + 250.0, -10.0),
                (x + 250.0 + w, -10.0),
                (x + w - 110.0, 650.0),
                (x - 110.0, 650.0),
            ],
            col,
        );
        let was = b.cv.clone();
        m.cv.each(|x, y, c| {
            if let Some(o) = was.get(x, y) {
                let mix = |i: usize| (0.62 * f64::from(o[i]) + 0.38 * f64::from(c[i])) as u8;
                b.cv.put(x, y, [mix(0), mix(1), mix(2)]);
            }
        });
    }
    b
}

/// Across the crack: a tooth's front edge, that edge's upper end, its back end; and the felt behind it.
fn teeth(b: &mut Board, side: usize, i: usize) {
    let red = REDS[side];
    let way = if side == 0 { 1.0 } else { -1.0 };
    let [base, front, top] = if side == 0 {
        [0.0, 14.0, 62.0]
    } else {
        [-66.0, -52.0, -4.0]
    };
    let all = if side == 0 {
        [-200.0, red + 21.0]
    } else {
        [red - 21.0, 700.0]
    };
    quad(b, all, if side == 0 { [-3.0, 72.0] } else { [-69.0, 3.0] }, INK);
    if side == 0 {
        quad(b, all, [62.0, 69.0], FELT[0]);
    }
    // a hand runs over them as the card opens, up to the red one
    let run = 11.0 - 1.15 * i as f64;
    let jump = |k: f64| {
        if (0.4..11.0).contains(&run) {
            12.0 * (1.0 - (k - run).abs() / 1.6).max(0.0)
        } else {
            0.0
        }
    };
    let pressed = i >= DOWN;
    for k in (0..TEETH).rev() {
        let m = red - way * WIDE * k as f64;
        let up = if k > 0 {
            jump(k as f64)
        } else if pressed {
            -8.0
        } else {
            0.0
        };
        let (a, z) = (m - 19.0, m + 19.0);
        let (face, light, dark, edge) = match k {
            0 if i >= UP && i.is_multiple_of(2) => ([255, 78, 70], RED[1], RED[2], RED[2]),
            0 => (RED[0], RED[1], RED[2], RED[2]),
            _ => (IV[0], WHITE, IV[1], IV[2]),
        };
        let mut t = b.sub();
        quad(&mut t, [a, z], [base, front + up], edge);
        quad(&mut t, [a, z], [front + up, top + up], face);
        quad(&mut t, [a, z], [front + up, front + up + 3.0], light);
        quad(&mut t, [z - 4.0, z], [front + up, top + up], dark);
        if k == 0 {
            quad(&mut t, [a + 4.0, a + 9.0], [front + 6.0 + up, top - 4.0 + up], RED[1]);
        }
        t.outline(INK);
        b.stamp(&t);
    }
    for k in (0..TEETH - 1).filter(|k| BLACKS[k % 7]) {
        let m = red - way * WIDE * (k as f64 + 0.5);
        let up = 0.5 * (jump(k as f64) + jump(k as f64 + 1.0));
        let mut t = b.sub();
        quad(&mut t, [m - 11.0, m + 11.0], [top - 33.0 + up, top + up], INK);
        quad(&mut t, [m - 11.0, m + 11.0], [top - 27.0 + up, top + up], [44, 48, 78]);
        quad(&mut t, [m - 8.0, m - 4.0], [top - 24.0 + up, top - 3.0 + up], EB[1]);
        t.outline(INK);
        b.stamp(&t);
    }
}

/// The bundle, half as big again as in the ring, and its wire to the red key.
fn bundle(b: &mut Board, side: usize, i: usize) {
    const BIG: f64 = 1.5;
    let to = at(REDS[side], if side == 0 { 38.0 } else { -28.0 });
    let key = if side == 0 {
        (to.0 + 14.0, to.1 - 12.0)
    } else {
        (to.0 - 36.0, to.1 - 14.0)
    };
    let small = |p: P2| (p.0 / BIG, p.1 / BIG);
    let mut d = b.sub().zoom(BIG);
    let spark = (i >= DOWN).then(|| ((i - DOWN) as f64 / 7.0 + 0.2).min(1.0));
    dynamite_on(&mut d, small(BUNDLES[side]), 5, Some(small(key)), spark);
    b.stamp(&d);
}

/// One long brass leg from under the big ball to the red key.
fn leg(b: &mut Board, side: usize, ball: &layout::Ball, i: usize) {
    if i < UP {
        return;
    }
    let big = ball.r / 22.0;
    let red = at(REDS[side], if side == 0 { 38.0 } else { -28.0 });
    let way = if side == 0 { -1.0 } else { 1.0 };
    let down = (red.0 + 3.0 * way, red.1 - 9.0);
    // it trembles
    let shy = if i.is_multiple_of(2) { 2.0 } else { -2.0 };
    let over = (red.0 + 24.0 * way + shy, red.1 - 24.0 - shy);
    let u = match i {
        _ if i >= DOWN => 1.0,
        _ if i == DOWN - 1 => -0.5,
        _ => 0.0,
    };
    let q = lerp2(over, down, u);
    if i >= DOWN {
        let since = i - DOWN;
        let k = [0.8, 1.15, 1.0][since.min(2)];
        let mut s = b.sub();
        s.poly(&star(red, 40.0 * k, 20.0 * k, 9, 0.2), WHITE);
        s.outline(INK);
        s.poly(&star(red, 26.0 * k, 14.0 * k, 9, 0.2), [255, 222, 92]);
        b.stamp(&s);
    }
    let mut l = Board::new((ball.cx, ball.cy), 300, 300).zoom(big);
    let to = ((q.0 - ball.cx) / big, (q.1 - ball.cy) / big);
    body::pedal(
        &mut l,
        (-11.0 * way, 18.0),
        to,
        (if i >= DOWN { 20.0 } else { 30.0 }) * way,
        0.85,
    );
    b.stamp(&l);
}

/// Picture `i` of the panel, over its base; the card shows each half only where it is that side's.
pub(super) fn draw(base: &mut RgbF, card: &Layout, i: usize) {
    let of = layout::side();
    for side in 0..2 {
        let slide = 2.2 * i as f64 * if side == 0 { 1.0 } else { -1.0 };
        let mut b = wallpaper(side, slide);
        teeth(&mut b, side, i);
        bundle(&mut b, side, i);
        leg(&mut b, side, &card.balls[side], i);
        b.cv.each(|x, y, c| {
            if x < 0 || y < 0 || x >= base.w as i32 || y >= base.h as i32 {
                return;
            }
            let (x, y) = (x as usize, y as usize);
            if (of.px(x, y)[0] > 0.0) == (side == 0) {
                for (d, s) in base.px_mut(x, y).iter_mut().zip(c) {
                    *d = f64::from(s);
                }
            }
        });
    }
}

/// How its face looks on picture `i`.
fn face(side: usize, i: usize) -> (Look, Flame, i32) {
    let foe = if side == 0 { 1 } else { -1 };
    let mut s = Look {
        bend: 8.0,
        ..Look::default()
    };
    let (kind, look) = match i {
        _ if i < VS => (Flame::Tall, foe),
        _ if i < UP => {
            // the VS slams down beside it
            let since = (i - VS) as f64;
            s.zig = 2.6 * (1.0 - since / 7.0);
            s.lid_lift = 7.0 * (1.0 - since / 3.0).max(0.0);
            (Flame::Slit, foe)
        }
        _ if i < DOWN => {
            s.bend = 1.0;
            (Flame::Wide, foe)
        }
        _ => {
            s.bend = 12.0;
            (Flame::Wide, foe)
        }
    };
    (s, kind, look)
}

/// What its big ball of radius `r` wears on picture `i`: behind it the lid, the case and its feet; before it its lip and the
/// candles, which are its eyes.
pub(super) fn worn(side: usize, r: f64, i: usize) -> [Img<u8>; 2] {
    let half = (3.0 * r).ceil();
    let big = r / 22.0;
    let inner = if side == 0 { 1.0 } else { -1.0 };
    let (s, kind, look) = face(side, i);
    let board = || {
        Board::new((half, half), half as i32, half as i32)
            .tilt(-5.0 * inner)
            .zoom(big)
    };
    let mut back = board();
    for f in [-1.0, 1.0] {
        // (the foot that is over the red key is the panel's)
        if i < UP || f != inner {
            body::pedal(&mut back, (11.0 * f, 28.0), (11.0 * f, 45.0), -8.0 * f, 1.0);
        }
    }
    body::lid(&mut back, &s);
    body::case(&mut back, false);
    body::prop(&mut back);
    let mut front = board();
    for f in [-1.0, 1.0] {
        // low, so that the name and the VS leave the flames free
        let aside = if f == inner { -3.0 } else { -7.0 };
        let top = body::arm(&mut front, f, 9.0, (aside * f, if side == 0 { 12.6 } else { 16.0 }));
        let p = front.at(top);
        let mut e = Board::over(&[p], 48.0);
        big_flame(&mut e, p, kind, look, i as f64 / 15.0 + 2.0 * f);
        front.stamp(&e);
    }
    let dx = if side == 0 { -14.0 } else { 6.0 };
    let mut m = Board::new((half + dx, half), half as i32, half as i32)
        .tilt(-5.0 * inner)
        .zoom(big);
    body::lip(&mut m, &s);
    front.stamp(&m);
    [picture(&back, half), picture(&front, half)]
}

fn picture(b: &Board, half: f64) -> Img<u8> {
    let n = 2 * half as usize + 1;
    let mut img = Img::<u8>::new(n, n, 4);
    b.cv.each(|x, y, [r, g, b]| {
        if x >= 0 && y >= 0 && (x as usize) < n && (y as usize) < n {
            img.px_mut(x as usize, y as usize).copy_from_slice(&[r, g, b, 255]);
        }
    });
    img
}

#[cfg(test)]
mod tests {
    use bf_core::dmath;

    use super::*;

    #[test]
    fn its_teeth_lie_along_the_cards_crack() {
        let d = layout::dd();
        assert!((d[0] - CO).abs() < 1e-9 && (d[1] + SI).abs() < 1e-9);
        assert!((dmath::hypot(CO, SI) - 1.0).abs() < 1e-9);
    }
}
