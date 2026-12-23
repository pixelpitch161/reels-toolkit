//! GLOCKENSPIEL's panel on the VS card: a Bavarian cloth of blue and white lozenges, and on it, along the crack, a real
//! glockenspiel: thirteen steel bars from long to short on two felt rails in a wooden case with brass corners. Two striped
//! mallets, held by the fighter's own ball, play a tune on it in octaves (the first two bars of "O du lieber Augustin"):
//! a struck bar flashes white, bends round its two pins, rings blue and settles back to steel.
//!
//! The card slides the whole panel along the crack and folds it over at the picture's edges. So the case ends before it
//! gets there, and the lozenges are cut so that a fold cannot be seen: half a lozenge's width and height go a whole number
//! of times into the picture's.
//!
//! Nothing here may read the fight: the app draws the card before there is one.

use bf_core::dmath;
use bf_picture::bold::px;
use bf_picture::camera::V3;
use bf_picture::img::RgbF;
use bf_picture::title::layout::{self, Layout};

use super::steel::{P2, bow, mix, rnd, scale, ss};

/// How many pictures the tune takes, at the card's 15 a second: two bars of three-four time, two pictures an eighth.
pub(super) const PICTURES: usize = 24;

/// A colour in the tenths the card cuts every panel into, a little over each step, so that its dither leaves it flat.
const fn tone(r: f64, g: f64, b: f64) -> V3 {
    [25.5 * r + 0.5, 25.5 * g + 0.5, 25.5 * b + 0.5]
}

const INK: V3 = tone(1.0, 0.0, 1.0);
const WHITE: V3 = tone(10.0, 10.0, 10.0);
/// The cloth's white lozenges and its seams.
const LINEN: V3 = tone(8.0, 9.0, 10.0);
/// The case: its wood, the wood's lit edge, the felt inside, the rails under the bars, its brass.
const WOOD: V3 = tone(5.0, 2.0, 1.0);
const WOOD_LIT: V3 = tone(8.0, 4.0, 2.0);
const FELT: V3 = tone(1.0, 1.0, 3.0);
const RAIL: V3 = tone(4.0, 1.0, 2.0);
const BRASS: V3 = tone(9.0, 7.0, 3.0);
const BRASS_LIT: V3 = tone(10.0, 10.0, 8.0);
const GOLD: V3 = tone(10.0, 8.0, 3.0);
const BRASS_DARK: V3 = tone(6.0, 4.0, 1.0);
/// A bar: its face, its shaded edge and its front side, at rest, ringing and struck.
const STEEL: [V3; 3] = [tone(7.0, 8.0, 9.0), tone(4.0, 5.0, 7.0), tone(2.0, 3.0, 5.0)];
const RINGING: [V3; 3] = [tone(4.0, 8.0, 10.0), tone(1.0, 6.0, 8.0), tone(0.0, 4.0, 6.0)];
const STRUCK: [V3; 3] = [WHITE, tone(8.0, 10.0, 10.0), tone(4.0, 7.0, 9.0)];
/// The mallets' stripes.
const STRIPE: V3 = tone(0.0, 5.0, 8.0);

/// A lozenge's width and height.
const LOZENGE: (f64, f64) = (36.0, 64.0);
/// The bars: how many, where the first starts along the crack, how far apart and how wide they are.
const BARS: usize = 13;
const FIRST: f64 = 112.0;
const PITCH: f64 = 25.2;
const WIDE: f64 = 17.0;
/// How far from the crack they start, and how long the first and the last one are.
const NEAR: f64 = 13.0;
const LONG: f64 = 74.0;
const SHORT: f64 = 40.0;
/// A bar's thickness on the screen.
const THICK: f64 = 3.0;
/// Where the pins hold a bar, from its middle (0) to its end (1).
const PIN: f64 = 0.552;
/// The tune: at which picture which bar of the lower octave is struck. (Its sound plays it from here.)
pub(super) const TUNE: [(usize, usize); 7] = [(0, 4), (6, 5), (8, 4), (10, 3), (12, 2), (16, 0), (20, 0)];
/// The upper mallet plays the same seven bars further up.
const OCTAVE: usize = 7;
/// How far from the middle of the ball its two mallets are held.
const HANDS: f64 = 20.0;
/// The shade under the name: how deep it is and how many pixels it takes to end.
const SHADE: (f64, f64) = (0.4, 22.0);
/// How far a struck bar's ends stand off, picture by picture: it bends to and fro and stops.
const SWING: [f64; 7] = [5.5, -4.5, 3.6, -2.6, 1.8, -1.0, 0.5];
/// Pictures its sparks fly.
const SPARKS: usize = 5;
/// Pictures a bar rings before it is plain steel again.
const RING: f64 = 10.0;

/// One half of the card with its own way round: `a` pixels along the crack and `s` away from it. The lower half is the
/// upper one turned half round, so both fighters have the long bars where their half has room for them.
#[derive(Clone, Copy)]
struct Half {
    lower: bool,
}

impl Half {
    /// The point of the picture.
    fn at(self, a: f64, s: f64) -> P2 {
        let (d, n) = (layout::dd(), layout::normal());
        let len = dmath::hypot(layout::DB[0] - layout::DA[0], layout::DB[1] - layout::DA[1]);
        let (a, s) = if self.lower { (len - a, -s) } else { (a, s) };
        (layout::DA[0] + d[0] * a + n[0] * s, layout::DA[1] + d[1] * a + n[1] * s)
    }

    /// The side of a bar that faces up the picture, where the light comes from.
    fn lit(self) -> f64 {
        if self.lower { -1.0 } else { 1.0 }
    }
}

/// How long bar `i` is.
fn length(i: usize) -> f64 {
    LONG + (SHORT - LONG) * i as f64 / (BARS - 1) as f64
}

/// The middle of bar `i` along the crack.
fn middle(i: usize) -> f64 {
    FIRST + PITCH * (i as f64 + 0.5)
}

/// How many pictures ago (round the loop) bar `i` was last struck, if it is one of the tune's.
fn since(i: usize, picture: usize) -> Option<usize> {
    TUNE.iter()
        .filter(|&&(_, b)| b == i || b + OCTAVE == i)
        .map(|&(at, _)| (picture + PICTURES - at) % PICTURES)
        .min()
}

/// Picture `i` of the tune, on the panel's base.
pub(super) fn draw(base: &mut RgbF, card: &Layout, i: usize) {
    cloth(base, card);
    let bare = base.clone();
    let halves = [false, true].map(|lower| Half { lower });
    for half in halves {
        case(base, half);
        for b in 0..BARS {
            bar(base, half, b, since(b, i));
        }
        for b in 0..BARS {
            if let Some(ago) = since(b, i) {
                ting(base, half, b, ago);
            }
        }
    }
    shade(base, &bare, card);
    for (half, ball) in halves.into_iter().zip(&card.balls) {
        let d = layout::dd();
        for (up, by) in [(0, -HANDS), (OCTAVE, HANDS)] {
            let by = by * half.lit();
            mallet(base, half, up, (ball.cx + d[0] * by, ball.cy + d[1] * by), i);
        }
    }
}

/// The name stands over one end of the case: what of the instrument lies under it (all that is not the `bare` cloth, which
/// is calm there already) is in its shade, so that it reads.
fn shade(base: &mut RgbF, bare: &RgbF, card: &Layout) {
    let side = layout::side();
    for y in 0..base.h {
        for x in 0..base.w {
            let word = &card.words[if side.px(x, y)[0] > 0.0 { 0 } else { 2 }];
            let off = |p: usize, mid: f64, half: f64| ((p as f64 - mid).abs() - half).max(0.0) / SHADE.1;
            // half a letter of the card's font is three of its pixels wide and high
            let half = 3.0 * f64::from(word.scale);
            let far = dmath::hypot(off(x, word.cx, half * word.text.len() as f64), off(y, word.cy, half));
            let k = 1.0 - SHADE.0 * (1.0 - ss(0.0, 1.0, far));
            if base.px(x, y) != bare.px(x, y) {
                for c in base.px_mut(x, y) {
                    *c *= k;
                }
            }
        }
    }
}

/// The lozenges: every other one white, each with a lit upper and a shaded lower half, sewn together with a pale seam.
fn cloth(base: &mut RgbF, card: &Layout) {
    let side = layout::side();
    for y in 0..base.h {
        for x in 0..base.w {
            let (u, v) = ((x as f64 + 0.5) / LOZENGE.0, (y as f64 + 0.5) / LOZENGE.1);
            let (p, q) = (u + v, u - v);
            let white = (p.floor() + q.floor()).rem_euclid(2.0) > 0.5;
            // how far down its lozenge this pixel is (0 the top corner, 1 the bottom one), and how near a seam
            let down = (p.rem_euclid(1.0) + 1.0 - q.rem_euclid(1.0)) / 2.0;
            let near = |c: f64| c.rem_euclid(1.0).min(1.0 - c.rem_euclid(1.0));
            let seam = near(p).min(near(q)) < 0.035;
            let s = side.px(x, y)[0];
            let word = &card.words[if s > 0.0 { 0 } else { 2 }];
            let calm = 1.0 - ss(0.4, 1.0, (y as f64 - word.cy).abs() / 70.0);
            let far = (s.abs() / 380.0).clamp(0.0, 1.0);
            let px = base.px_mut(x, y);
            let here = [px[0], px[1], px[2]];
            let c = if seam {
                mix(here, LINEN, 0.42 - 0.2 * far - 0.12 * calm)
            } else if white {
                scale(mix(here, LINEN, 0.9 - 0.42 * far - 0.36 * calm), 1.04 - 0.14 * down)
            } else {
                scale(here, 1.08 - 0.2 * down)
            };
            px.copy_from_slice(&c);
        }
    }
}

/// The wooden case with its brass corners, the felt in it and the two rails the bars lie on.
fn case(base: &mut RgbF, half: Half) {
    let (a0, a1) = (FIRST, FIRST + PITCH * BARS as f64);
    // its outline, `g` pixels out from the felt
    let frame = |g: f64| -> Vec<P2> {
        let slope = (LONG - SHORT) / (a1 - a0);
        [
            half.at(a0 - g, NEAR - 5.0 - g),
            half.at(a1 + g, NEAR - 5.0 - g),
            half.at(a1 + g, NEAR + SHORT + 6.0 + g - slope * g),
            half.at(a0 - g, NEAR + LONG + 6.0 + g + slope * g),
        ]
        .to_vec()
    };
    let moved = |pts: Vec<P2>, by: f64| -> Vec<P2> { pts.iter().map(|p| (p.0 + 0.5 * by, p.1 + by)).collect() };
    for by in [7.0, 5.0] {
        dim_poly(base, &moved(frame(5.0), by), 0.72);
    }
    px::ink_poly(base, &frame(5.0), WOOD, 1.0);
    px::polyline(base, &closed(frame(4.0)), 1.6, WOOD_LIT, 1.0);
    px::ink_poly(base, &frame(0.0), FELT, 1.0);
    for v in [0.5 - PIN / 2.0, 0.5 + PIN / 2.0] {
        let (p, q) = (half.at(a0, NEAR + LONG * v), half.at(a1, NEAR + SHORT * v));
        px::line(base, p, q, 5.0, RAIL, 1.0);
    }
    for c in frame(2.5) {
        px::ink_disc(base, c, 4.2, BRASS, 1.0);
        px::disc(base, (c.0 - 1.0, c.1 - 1.0), 1.4, BRASS_LIT, 1.0);
    }
}

/// `pts` with the first one again at the end.
fn closed(mut pts: Vec<P2>) -> Vec<P2> {
    if let Some(&p) = pts.first() {
        pts.push(p);
    }
    pts
}

/// Darkens everything in the shape.
fn dim_poly(base: &mut RgbF, pts: &[P2], k: f64) {
    let (lo, hi) = super::steel::bounds(pts);
    for y in lo.1.max(0.0) as usize..=(hi.1.max(0.0) as usize).min(base.h - 1) {
        for x in lo.0.max(0.0) as usize..=(hi.0.max(0.0) as usize).min(base.w - 1) {
            if super::steel::inside(pts, x as f64 + 0.5, y as f64 + 0.5) {
                for v in base.px_mut(x, y) {
                    *v *= k;
                }
            }
        }
    }
}

/// Bar `i`, struck `ago` pictures ago.
fn bar(base: &mut RgbF, half: Half, i: usize, ago: Option<usize>) {
    const STEPS: usize = 10;
    let (mid, len) = (middle(i), length(i));
    let age = ago.unwrap_or(PICTURES) as f64;
    let swing = ago.and_then(|n| SWING.get(n)).copied().unwrap_or(0.0);
    let ring = 1.0 - ss(1.0, RING, age);
    let state = |n: usize| -> V3 {
        if age < 0.5 {
            STRUCK[n]
        } else {
            tenths(mix(STEEL[n], RINGING[n], ring))
        }
    };
    // the stripe of its face from `w0` to `w1` across it (-1 its lower edge on the picture, 1 its upper one), `down` lower
    let stripe = |w0: f64, w1: f64, down: f64| -> Vec<P2> {
        let edge = |w: f64, j: usize| {
            let u = j as f64 / STEPS as f64;
            let p = half.at(mid + half.lit() * w * WIDE / 2.0, NEAR + len * u);
            (p.0, p.1 - swing * bow((2.0 * u - 1.0).abs()) + down)
        };
        let mut pts: Vec<P2> = (0..=STEPS).map(|j| edge(w0, j)).collect();
        pts.extend((0..=STEPS).rev().map(|j| edge(w1, j)));
        pts
    };
    dim_poly(base, &stripe(-1.0, 1.0, THICK + 4.0), 0.6);
    for down in [THICK, 0.0] {
        px::polyline(base, &closed(stripe(-1.0, 1.0, down)), 3.0, INK, 1.0);
    }
    for down in [THICK, THICK - 1.0, 1.0] {
        px::poly(base, &stripe(-1.0, 1.0, down), state(2), 1.0);
    }
    px::poly(base, &stripe(-1.0, 1.0, 0.0), state(0), 1.0);
    px::poly(base, &stripe(-1.0, -0.62, 0.0), state(1), 1.0);
    px::poly(base, &stripe(0.18, 0.46, 0.0), WHITE, 1.0);
    px::poly(base, &stripe(0.84, 1.0, 0.0), WHITE, 1.0);
    for r in [-PIN, PIN] {
        let p = half.at(mid, NEAR + len * (0.5 + r / 2.0));
        let c = (p.0.floor() + 0.5, p.1.floor() + 0.5);
        px::disc(base, c, 2.3, INK, 1.0);
        px::disc(base, (c.0, c.1 + 1.0), 0.6, STEEL[1], 1.0);
    }
}

/// What a strike on bar `i` throws up, `ago` pictures later: a star under the mallet's head and sparks off both
/// ends of the bar.
fn ting(base: &mut RgbF, half: Half, i: usize, ago: usize) {
    let (mid, len) = (middle(i), length(i));
    let age = ago as f64;
    if ago < 2 {
        let c = half.at(mid, NEAR + 0.5 * len);
        px::ink_star(
            base,
            c,
            15.0 - 5.0 * age,
            6.0 - 2.0 * age,
            8,
            0.2 + 0.4 * age,
            GOLD,
            1.0,
        );
    }
    if (1..SPARKS).contains(&ago) {
        for (n, end) in [(0, -1.0), (1, 1.0)] {
            for j in 0..3 {
                let seed = (i * 16 + n * 4 + j) as u64;
                let way = (rnd(seed, 1) - 0.5) * 9.0;
                let q = half.at(
                    mid + way * age * 0.6,
                    NEAR + len * (0.5 + 0.5 * end) + end * age * (3.0 + 2.5 * rnd(seed, 2)),
                );
                let size = if ago < SPARKS - 2 { 1.6 } else { 0.8 };
                px::disc(base, q, size + 1.0, INK, 1.0);
                px::disc(base, q, size, if j == 0 { WHITE } else { BRASS_LIT }, 1.0);
            }
        }
    }
}

/// `c` moved to the nearest of the card's tenths, so it stays flat.
fn tenths(c: V3) -> V3 {
    c.map(|v| (v / 25.5).round() * 25.5 + 0.5)
}

/// A mallet at `picture`: over the bar it strikes next, from the one it struck last, its stick held by the ball at `hand`.
fn mallet(base: &mut RgbF, half: Half, up: usize, hand: P2, picture: usize) {
    let (spot, high) = head(half, up, picture as f64);
    let c = (spot.0, spot.1 - 5.0 - high);
    // its shadow on the bars, smaller the higher it is
    let r = 6.5 - 0.06 * high;
    dim_oval(base, (spot.0 + 1.0, spot.1 + 3.0), r, 0.6 * r, 0.55);
    let to = (hand.0, hand.1);
    stick(base, c, to);
    px::ink_disc(base, c, 6.0, BRASS, 1.0);
    px::disc(base, (c.0 + 0.8, c.1 + 1.2), 4.4, BRASS_DARK, 1.0);
    px::disc(base, (c.0 - 0.6, c.1 - 0.8), 4.4, BRASS, 1.0);
    px::disc(base, (c.0 - 2.0, c.1 - 2.2), 1.6, BRASS_LIT, 1.0);
}

/// Where the head of the mallet `up` bars up is at picture `x` over the bars, and how high.
fn head(half: Half, up: usize, x: f64) -> (P2, f64) {
    let n = TUNE.len();
    let j = TUNE.iter().rposition(|s| s.0 as f64 <= x).unwrap_or(n - 1);
    let (from, to) = (TUNE[j], TUNE[(j + 1) % n]);
    let gap = ((to.0 + PICTURES - from.0) % PICTURES) as f64;
    let u = (x - from.0 as f64) / gap;
    let place = |b: usize| (middle(b + up), NEAR + 0.5 * length(b + up));
    let (p, q) = (place(from.1), place(to.1));
    let k = ss(0.1, 0.8, u);
    let high = 4.0 * u * (1.0 - u) * (7.0 + 5.0 * gap);
    (half.at(p.0 + (q.0 - p.0) * k, p.1 + (q.1 - p.1) * k), high)
}

/// A mallet's striped stick from its head to the hand.
fn stick(base: &mut RgbF, a: P2, b: P2) {
    let len = dmath::hypot(b.0 - a.0, b.1 - a.1).max(1.0);
    let d = ((b.0 - a.0) / len, (b.1 - a.1) / len);
    px::line(base, a, b, 7.0, INK, 1.0);
    px::line(base, a, b, 4.6, WHITE, 1.0);
    let mut s = 8.0;
    while s < len {
        let e = (s + 5.0).min(len);
        px::line(
            base,
            (a.0 + d.0 * s, a.1 + d.1 * s),
            (a.0 + d.0 * e, a.1 + d.1 * e),
            4.6,
            STRIPE,
            1.0,
        );
        s += 12.0;
    }
}

/// Darkens an oval.
fn dim_oval(base: &mut RgbF, c: P2, rx: f64, ry: f64, k: f64) {
    let pts: Vec<P2> = (0..16)
        .map(|i| {
            let a = dmath::TAU * f64::from(i) / 16.0;
            (c.0 + rx * dmath::cos(a), c.1 + ry * dmath::sin(a))
        })
        .collect();
    dim_poly(base, &pts, k);
}
