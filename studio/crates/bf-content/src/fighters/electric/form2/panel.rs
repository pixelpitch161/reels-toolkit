//! The VS card: a wall of half stacks behind the Electric, a bolt for a divider, and the enemy at its other end, seen through.
//! The Electric looks up and away.

use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::{Img, RgbF};
use bf_picture::sprite::render_sprite;
use bf_picture::title::Sticker;
use bf_picture::title::layout::Layout;

use super::art::{blast, bolt};
use super::ink::{BONE, Fit, INK, Mask, P2, PALE, Pen, Sprite, sprite};
use super::split::Paint;

/// The stacks are a backdrop: four dark greens, and one orange lamp each.
const DEEP: V3 = [8.0, 34.0, 30.0];
const LOW: V3 = [16.0, 58.0, 46.0];
const MID: V3 = [26.0, 82.0, 62.0];
const HIGH: V3 = [58.0, 140.0, 98.0];
/// One stack with its gap (pixels), and how the wall begins.
const STACK: P2 = (92.0, 118.0);
const FROM: P2 = (-26.0, -52.0);
/// The pictures of the moving wall: one beat, at 15 a second.
pub(in crate::fighters::electric) const FRAMES: usize = 6;

/// The divider's bolt, for the Electric in the top left corner, and how wide it is at each bend.
const LINE: [P2; 8] = [
    (384.0, 140.0),
    (330.0, 214.0),
    (300.0, 196.0),
    (236.0, 286.0),
    (204.0, 266.0),
    (120.0, 366.0),
    (92.0, 342.0),
    (-14.0, 478.0),
];
const WIDE: [f64; 8] = [34.0, 34.0, 32.0, 32.0, 32.0, 32.0, 32.0, 34.0];
/// How far its neck leans, and how large it and the glasses are drawn.
const LEANS: f64 = 0.34;
const NECK: f64 = 1.95;
const GLASSES: f64 = 2.0;

/// Draws with the pen on a copy of `base` and writes the copy back.
fn over(base: &mut RgbF, draw: impl FnOnce(&mut Pen<'_>)) {
    let mut arr: Img<f32> = Img::new(base.w, base.h, 3);
    for (a, b) in arr.data.iter_mut().zip(&base.data) {
        *a = *b as f32;
    }
    draw(&mut Pen::on(&mut arr, false));
    for (a, b) in arr.data.iter().zip(&mut base.data) {
        *b = f64::from(*a);
    }
}

/// What the pen draws, by itself, `w` by `h` pixels: the colours, and how much of each pixel is covered.
fn alone(w: usize, h: usize, draw: impl Fn(&mut Pen<'_>)) -> (Img<f32>, Vec<f32>) {
    let on = |v: f32| {
        let mut arr: Img<f32> = Img::new(w, h, 3);
        arr.data.fill(v);
        draw(&mut Pen::on(&mut arr, false));
        arr
    };
    // (on black and on white: what is the same on both is covered)
    let (mut black, white) = (on(0.0), on(255.0));
    let mut a = Vec::with_capacity(w * h);
    for (b, w) in black
        .data
        .as_chunks_mut::<3>()
        .0
        .iter_mut()
        .zip(white.data.as_chunks::<3>().0)
    {
        let v = (1.0 - (w[1] - b[1]) / 255.0).clamp(0.0, 1.0);
        if v > 0.0 {
            b.iter_mut().for_each(|c| *c /= v);
        }
        a.push(v);
    }
    (black, a)
}

/// The same as an RGBA picture.
fn picture(n: usize, draw: impl Fn(&mut Pen<'_>)) -> Img<u8> {
    let (rgb, a) = alone(n, n, draw);
    let mut out: Img<u8> = Img::new(n, n, 4);
    for ((o, c), a) in out
        .data
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(rgb.data.as_chunks::<3>().0)
        .zip(a)
    {
        for i in 0..3 {
            o[i] = c[i].clamp(0.0, 255.0) as u8;
        }
        o[3] = (a * 255.0) as u8;
    }
    out
}

/// A point of the card for the Electric in corner `side`: the other corner is the first one turned about.
fn turned(side: usize, q: P2) -> P2 {
    if side == 0 { q } else { (W as f64 - q.0, H as f64 - q.1) }
}

/// One half stack: a head with a row of knobs and a lamp, under it a cabinet with four cones, `push` pixels out.
fn stack(pen: &mut Pen<'_>, x: f64, y: f64, push: f64, lamp: bool) {
    let bar = |x0: f64, y0: f64, x1: f64, y1: f64| {
        Mask::of(x + x0, y + y0, x + x1, y + y1, |u, v| {
            u >= x + x0 && u < x + x1 && v >= y + y0 && v < y + y1
        })
    };
    let dot = |u: f64, v: f64, r: f64| Mask::ell((x + u, y + v), r, r);
    pen.put(&bar(0.0, 0.0, 90.0, 116.0), DEEP);
    let head = bar(3.0, 3.0, 87.0, 25.0);
    pen.put(&head, MID);
    pen.put(&bar(3.0, 3.0, 87.0, 5.0), HIGH);
    pen.put(&bar(9.0, 9.0, 81.0, 20.0), LOW);
    for i in 0..6 {
        pen.put(&dot(17.0 + 9.0 * f64::from(i), 14.5, 2.8), [170.0, 226.0, 190.0]);
    }
    pen.put(
        &dot(74.0, 14.5, 3.4),
        if lamp {
            [255.0, 190.0, 90.0]
        } else {
            [255.0, 150.0, 40.0]
        },
    );
    pen.put(&bar(3.0, 28.0, 87.0, 113.0), MID);
    pen.put(&bar(3.0, 28.0, 87.0, 30.0), HIGH);
    for u in [25.0, 65.0] {
        for v in [49.0, 91.0] {
            pen.put(&dot(u, v, 18.0), DEEP);
            pen.put(&dot(u, v, 16.0 + 0.4 * push), [34.0, 100.0, 72.0]);
            pen.put(&dot(u, v, 12.5 + push), LOW);
            pen.put(&dot(u, v, 5.5 + push), [44.0, 120.0, 84.0]);
        }
    }
}

/// Picture `i` of the wall: every cone jumps on the beat, one stack after the other.
pub(in crate::fighters::electric) fn wall(base: &mut RgbF, i: usize) {
    over(base, |pen| {
        for r in 0..7 {
            for q in 0..5 {
                let late = (q + r) % 2;
                let push = [2.6, 1.6, 0.8, 0.3, 0.0, 0.0][(i + FRAMES - late) % FRAMES];
                stack(
                    pen,
                    FROM.0 + STACK.0 * q as f64,
                    FROM.1 + STACK.1 * r as f64,
                    push,
                    push > 1.0,
                );
            }
        }
    });
}

/// The bolt that divides the card, a limb of it through the VS, and the burst where it has the enemy.
pub(in crate::fighters::electric) fn across(side: usize, card: &Layout) -> (RgbF, Img<f64>) {
    let foe = card.balls[1 - side];
    let (rgb, a) = alone(W, H, |pen| {
        let p: Vec<P2> = LINE.iter().map(|q| turned(side, *q)).collect();
        let limb: Vec<P2> = [LINE[3], (262.0, 316.0), (252.0, 334.0), (292.0, 352.0)]
            .iter()
            .map(|q| turned(side, *q))
            .collect();
        bolt(pen, &p, &WIDE, &[(limb, vec![16.0, 15.0, 13.0, 4.0])], side);
        blast(pen, (foe.cx, foe.cy), 1.62 * foe.r, 9);
    });
    let (mut out, mut cover) = (Img::new(W, H, 3), Img::new(W, H, 1));
    for (o, c) in out.data.iter_mut().zip(&rgb.data) {
        *o = f64::from(*c);
    }
    for (o, a) in cover.data.iter_mut().zip(&a) {
        *o = f64::from(*a);
    }
    (out, cover)
}

/// Behind its ball the neck, in front of it the glasses.
pub(super) fn worn(r: f64, paint: &Paint) -> [Img<u8>; 2] {
    let k = r / 60.0;
    let n = 2 * (225.0 * k).ceil() as usize;
    let c = (n as f64 / 2.0, n as f64 / 2.0);
    let neck = picture(n, |pen| {
        let f = Fit::at((c.0 + 20.0 * k, c.1 - 46.0 * k)).turned(LEANS).scaled(NECK * k);
        sprite("headstock").draw_with(pen, &f, (15.5, 84.0), |_, _, c| Some(paint.dyed(c)));
    });
    let glasses = picture(n, |pen| {
        let spr: &Sprite = sprite("glasses_front_glint");
        let f = Fit::at((c.0 - 6.0 * k, c.1 - 20.0 * k))
            .turned(-0.10)
            .scaled(GLASSES * k);
        spr.draw(pen, &f);
    });
    [neck, glasses]
}

/// A moment after both names are there: the enemy as the lightning sees it.
pub(in crate::fighters::electric) fn seen_through(side: usize, card: &Layout) -> Option<Sticker> {
    let foe = 1 - side;
    let (mesh, yaw, roll) = crate::picture::portrait(&card.words[2 * foe].text)?;
    let r = card.balls[foe].r;
    let spr = render_sprite(&mesh, (0.86 * r) as u32, yaw, roll);
    let n = 2 * (1.35 * r).ceil() as usize;
    let c = (n as f64 / 2.0, n as f64 / 2.0);
    let ray = |grown: f64| {
        picture(n, |pen| {
            let r = r * grown;
            pen.put(&Mask::ell(c, r + 5.0, r + 5.0), INK);
            pen.put(&Mask::ell(c, r + 3.0, r + 3.0), PALE);
            pen.put(&Mask::ell(c, r, r), [12.0, 12.0, 26.0]);
            let shine = Mask::ell(c, r - 4.0, r - 4.0).minus(&Mask::ell((c.0 - 3.0, c.1 - 4.0), r - 7.0, r - 7.0));
            pen.put(&shine, [52.0, 58.0, 96.0]);
            let (x0, y0) = ((c.0 - spr.w as f64 / 2.0) as i64, (c.1 - spr.h as f64 / 2.0) as i64);
            for y in 0..spr.h {
                for x in 0..spr.w {
                    let q = spr.px(x, y);
                    if q[3] > 0 {
                        let lum = (u32::from(q[0]) + u32::from(q[1]) + u32::from(q[2])) / 3;
                        let col = if lum < 62 { [150.0, 166.0, 196.0] } else { BONE };
                        pen.dot(x0 + x as i64, y0 + y as i64, col, 1.0);
                    }
                }
            }
        })
    };
    let (big, mid, usual) = (ray(1.22), ray(1.1), ray(1.0));
    let mut pics = vec![big, mid];
    pics.extend(std::iter::repeat_n(usual, 7));
    pics.push(Img::new(2, 2, 4));
    Some(Sticker {
        ball: foe,
        from: 0.16,
        fps: 15.0,
        pics,
    })
}
