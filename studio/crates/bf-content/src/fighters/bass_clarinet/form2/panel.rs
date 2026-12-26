//! The VS card. Its big ball wears everything already: tutu, tiara, long gloves. On the upper half it stands on the slanting line on
//! one toe and has its other shoe in the enemy's face; on the lower half it bows deep before the public, and the leg that
//! goes up behind it does the same. Roses lie about. When the card breaks, its ball falls out of all that and lands in the
//! ring as plain as the enemy's; there it gets dressed again ([`super::before`]).
//!
//! Nothing here may read the fight: the app draws the card before there is one.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::config::{H, W};
use bf_picture::img::{Img, RgbF};
use bf_picture::title::Sticker;
use bf_picture::title::layout::{self, Layout};

use super::body::{Arm, Body, Leg, Part, RIG_R, UP_TOE, wide};
use super::drapes;
use super::lay::{Board, INK, Lay, P2, Tone};
use super::pen::{lerp, lerp_p, polar, pop, rnd, spring};
use super::soldier::bang;

/// How many pictures the kick has, at how many a second, and the one on which the shoe is there.
const PICS: usize = 24;
const FPS: f64 = 30.0;
const HITS: usize = 6;
/// The kick begins as the enemy's ball comes to rest (seconds after its name).
const FROM: f64 = 0.10;
/// How far what it wears reaches from the middle of its ball, in radii.
const REACH: f64 = 3.7;

/// How it stands on the card, without its free leg. `lower`: on the lower half.
fn posed(lower: bool) -> Body {
    let mut b = if lower { Body::curtsey(3.0) } else { Body::stand(3.0) };
    // (a small skirt: neither the line nor the VS leaves room for a big one)
    if lower {
        b.up = UP_TOE;
        b.tutu.at = (0.0, -5.0);
        (b.tutu.rx, b.tutu.ry) = (33.0, 27.0);
        b.stand = Leg::new((-6.0, 14.0), (-12.0, 34.0), (-7.0, 52.0), (-3.0, 68.0), -1.0).on_peg();
        b.arms = [
            Arm::new((-22.0, 4.0), (-46.0, 2.0), (-62.0, 20.0)),
            Arm::new((22.0, 4.0), (44.0, 0.0), (58.0, 16.0)),
        ];
        b.tiara.off = (0.0, 6.0);
    } else {
        b.arms = wide(-13.0);
        b.stand = Leg::new((-2.0, 24.0), (-3.0, 36.0), (0.0, 48.0), (0.0, 61.0), -1.0).on_peg();
        b.tutu.roll = -0.20;
        b.tutu.at.1 = 21.0;
        (b.tutu.rx, b.tutu.ry) = (33.0, 11.0);
        b.tiara.off = (0.0, 6.0);
    }
    b.free = b.stand;
    b
}

/// A card's ball: its middle, and pixels to a rig pixel.
fn board(at: P2, r: f64) -> Board {
    Board::new(at, r / RIG_R, 0.0, false)
}

/// A dark line round everything that is on it, `n` pixels wide: things are big here.
fn bold(l: &Lay, n: i32) -> Lay {
    let mut out = Lay::new();
    l.each(|x, y, _| {
        for (i, j) in (-n..=n).flat_map(|j| (-n..=n).map(move |i| (i, j))) {
            if i * i + j * j <= n * n + 1 {
                out.put(x + i, y + j, INK);
            }
        }
    });
    out.lay(l);
    out
}

/// Cuts the square `half` pixels round `c` out of a layer, as a picture with holes.
fn cut_out(l: &Lay, c: P2, half: i32) -> Img<u8> {
    let n = (2 * half) as usize;
    let mut out = Img::<u8>::new(n, n, 4);
    let (x0, y0) = (c.0.round() as i32 - half, c.1.round() as i32 - half);
    l.each(|x, y, col| {
        let (i, j) = (x - x0, y - y0);
        if i >= 0 && j >= 0 && i < 2 * half && j < 2 * half {
            out.px_mut(i as usize, j as usize)
                .copy_from_slice(&[col[0], col[1], col[2], 255]);
        }
    });
    out
}

/// What it wears behind its ball and before it, for a ball of `r` pixels with its middle at `at`.
fn dress(lower: bool, at: P2, r: f64) -> [Lay; 2] {
    let (body, b) = (posed(lower), board(at, r));
    [Part::Back, Part::Front].map(|part| bold(&body.draw(&b, part), 1))
}

/// What its big ball wears ([`bf_picture::look::Look::title_worn`]).
pub(in super::super) fn worn(side: usize, r: f64) -> [Img<u8>; 2] {
    // (a layer is as big as the picture: the ball is put where nothing of it that can be seen is cut off)
    let at = if side == 0 {
        (0.27 * W as f64, 0.35 * H as f64)
    } else {
        (0.73 * W as f64, 0.60 * H as f64)
    };
    let half = (REACH * r).ceil().max(1.0) as i32;
    dress(side == 1, at, r).map(|l| cut_out(&l, at, half))
}

/// Its kicking leg on picture `i`, in pixels of the card, from its own ball (`own`, `r`) to the enemy's face.
fn leg(lower: bool, own: P2, r: f64, face: P2, i: usize) -> Leg {
    let k = r / RIG_R;
    let hit = HITS as f64;
    let x = i as f64;
    // wound up, whipped out, and then its toe grinds
    let whip = [0.0, 0.0, -0.10, -0.12, 0.22, 0.72];
    let out = whip
        .get(i)
        .copied()
        .unwrap_or(1.0 + 0.10 * spring((x - hit) / FPS, 6.0, 9.0));
    let grind = if i > HITS {
        0.05 * dmath::sin(TAU * 5.0 * (x - hit) / FPS)
    } else {
        0.0
    };
    let l = if lower {
        // up behind its skirt, over the knee, and down on the enemy
        let hip = (own.0 - 2.0 * k, own.1 - 30.0 * k);
        let knee = (own.0 - 3.0 * k, own.1 - 69.0 * k);
        let to = dmath::atan2(face.1 - knee.1, face.0 - knee.0);
        let to = if to < 0.0 { to + TAU } else { to };
        let far = dmath::hypot(face.0 - knee.0, face.1 - knee.1);
        let a = lerp(1.62 * PI, to, out) + 0.3 * grind;
        let long = lerp(46.0 * k, far, out.clamp(0.0, 1.1));
        let ankle = polar(knee, a, long - 19.0 * k);
        let toe = polar(ankle, a - 0.10 + 2.0 * grind, 19.0 * k);
        Leg::new(hip, knee, ankle, toe, -1.0)
    } else {
        let hip = (own.0 + 4.0 * k, own.1 + 47.0 * k);
        let tuck = (own.0 + 14.0 * k, own.1 + 63.0 * k);
        let b = Board::new((0.0, 0.0), k, 0.0, false);
        let mut l = Leg::to(b.back(hip), b.back(lerp_p(tuck, face, out)));
        for p in [&mut l.hip, &mut l.knee, &mut l.ankle, &mut l.toe] {
            *p = b.at(*p);
        }
        l.toe = polar(
            l.ankle,
            dmath::atan2(l.toe.1 - l.ankle.1, l.toe.0 - l.ankle.0) + 2.0 * grind,
            20.0 * k,
        );
        l
    };
    Leg {
        foot: 1.14,
        ..l.thick(k)
    }
}

/// The kick, on the enemy's ball ([`bf_picture::look::Look::title_sticker`]).
pub(in super::super) fn sticker(side: usize, card: &Layout) -> Sticker {
    let (own, foe) = (card.balls[side], card.balls[1 - side]);
    let lower = side == 1;
    let (me, at) = ((own.cx, own.cy), (foe.cx, foe.cy));
    // where the shoe meets the glass
    let way = if lower { 0.06 * PI } else { 1.03 * PI };
    let face = polar(at, way, 0.60 * foe.r);
    let half = {
        let far = (me.0 - at.0).abs().max((me.1 - at.1).abs());
        (far + 1.2 * own.r) as i32
    };
    // the leg comes out from under its skirt and from behind its ball
    let mut over = Lay::new();
    let [back, front] = dress(lower, me, own.r);
    let skirt = if lower { back } else { front };
    over.lay(&skirt);
    over.cut(&board(me, own.r), Tone::flat(INK), |c| {
        c.disc((0.0, 0.0), RIG_R);
    });
    let b = Board::new((0.0, 0.0), 1.0, 0.0, false);
    let pics = (0..PICS)
        .map(|i| {
            let mut l = Lay::new();
            let u = (i as f64 - HITS as f64) / 11.0;
            let edge = polar(at, way, 0.86 * foe.r);
            bang(&mut l, edge, 0.95 * foe.r, u, 9700);
            let mut one = Lay::new();
            let kick = leg(lower, me, own.r, face, i);
            kick.draw(&mut one, &b);
            l.lay(&bold(&one, 1));
            if i >= HITS {
                // the glass gives way under it
                let q = pop((i - HITS) as f64 / 4.0);
                for (j, a) in [-1.05, -0.62, 0.62, 1.05].into_iter().enumerate() {
                    let a = way + PI + a;
                    let far = [17.0, 23.0, 23.0, 17.0][j];
                    let p = polar(kick.toe, a, 13.0);
                    l.cut(&b, Tone::flat([255, 255, 255]), |c| {
                        c.rod(p, polar(p, a, 0.5 * far * q), 3.0, 1.6);
                    });
                }
            }
            l.keep(|x, y| over.get(x, y).is_none());
            cut_out(&l, at, half)
        })
        .collect();
    Sticker {
        ball: 1 - side,
        from: FROM,
        fps: FPS,
        pics,
    }
}

/// Roses on its half of the card, and petals ([`bf_picture::look::Look::title_deco`]).
pub(in super::super) fn deco(side: usize, card: &Layout) -> (RgbF, Img<f64>) {
    let side_of = layout::side();
    let mine = |p: P2, far: f64| {
        let (x, y) = (
            p.0.clamp(0.0, W as f64 - 1.0) as usize,
            p.1.clamp(0.0, H as f64 - 1.0) as usize,
        );
        let s = side_of.px(x, y)[0];
        if side == 0 { s > far } else { s < -far }
    };
    let own = card.balls[side];
    let mut l = Lay::new();
    let (mut roses, mut petals) = (0, 0);
    for i in 0..400_u64 {
        let p = (W as f64 * rnd(9800, i), H as f64 * rnd(9801, i));
        let off = dmath::hypot(p.0 - own.cx, p.1 - own.cy);
        let on_word = card
            .words
            .iter()
            .any(|w| (p.1 - w.cy).abs() < 0.5 * f64::from(w.effect_h()) + 10.0);
        if !mine(p, 26.0) || off < 1.5 * own.r {
            continue;
        }
        if roses < 9 && !on_word && i % 3 == 0 {
            let turn = TAU * rnd(9802, i);
            drapes::stalk(&mut l, p, turn, 2.1);
            drapes::bloom(&mut l, p, turn, 2.1, i % 2 == 0);
            roses += 1;
        } else if petals < 34 {
            drapes::petal(&mut l, p, TAU * rnd(9803, i), 1.2 + 0.9 * rnd(9804, i));
            petals += 1;
        }
    }
    let mut pic = RgbF::new(W, H, 3);
    let mut on = Img::<f64>::new(W, H, 1);
    l.each(|x, y, col| {
        let (x, y) = (x as usize, y as usize);
        for (d, v) in pic.px_mut(x, y).iter_mut().zip(col) {
            *d = f64::from(v);
        }
        on.px_mut(x, y)[0] = 1.0;
    });
    (pic, on)
}
