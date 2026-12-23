//! The sign over the ring at the end of a JOUST: an old shop's enamel sign on two chains, LOSES DAILY / SINCE 1908. It drops
//! out of the dark while the enemy flies, its chains catch it as the enemy hits the corner, and it hangs there to be read;
//! then it is hauled up again. For the left fighter's ribbon, which comes in where it hangs, it is let down a little.

use bf_core::dmath::{self, PI};
use bf_picture::bold::px::Surface;
use bf_picture::camera::V3;
use bf_picture::font;
use bf_picture::look::Pic;
use bf_picture::ring::PictureCtx;

use super::joust::{RIM, SLAM};
use super::joust_lance::gap;
use super::steel::{BRASS, BRASS_DARK, BRASS_LIGHT, INK, P2, WHITE, mix, ramp, ss};

const LINES: [&str; 2] = ["LOSES DAILY", "SINCE 1908"];
/// Its letters' size, and their colours: the enamel's cream, and gold.
const SIZE: u32 = 3;
const LETTERS: [V3; 2] = [[255.0, 248.0, 230.0], [255.0, 214.0, 92.0]];
/// Its enamel, from the top down.
const ENAMEL: [V3; 3] = [[176.0, 26.0, 44.0], [146.0, 16.0, 38.0], [112.0, 8.0, 34.0]];
/// The middle of the frame; half its width and its height; how round its corners are cut out (pixels).
const MIDDLE: i32 = 180;
const HALF: f64 = 109.0;
const HIGH: f64 = 55.0;
const NOTCH: f64 = 7.0;
/// The first line's upper edge under the sign's, and from line to line.
const PAD: i32 = 6;
const LINE: i32 = 22;
/// Its upper edge: its words begin where the apps leave the frame free, and they end over the right fighter's ribbon. It is
/// let down so much to hang under the left fighter's ribbon, in so many beats.
const TOP: f64 = 90.0;
const LOWER: f64 = 40.0;
const LETS_DOWN: f64 = 0.4;
/// Its chains, from its middle.
const CHAINS: i32 = 84;
/// Beats: it starts to fall; its chains are tight, while the beaten horse bolts; it is hauled up again, and gone.
pub(super) const SIGN_FALLS: f64 = 7.2;
pub(super) const SIGN_TIGHT: f64 = 7.62;
const STAYS: f64 = 12.0;
const AWAY: f64 = 0.55;
/// If the fight leaves it less than so many beats, it does not come; it has been read after so many.
const LEAST: f64 = 1.3;
const ENOUGH: f64 = 3.0;
/// The words on it that the light runs over: when, for how long (beats).
const GLINTS: [f64; 2] = [8.9, 10.9];
const GLINT: f64 = 0.4;

/// The sign of one JOUST.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sign {
    /// The beat it is hauled up at.
    leaves: f64,
    /// The beat by which it hangs lower.
    lower: Option<f64>,
}

impl Sign {
    /// Fighter `k`'s, for a JOUST whose beats `beat_at` tells: nothing when the fight ends too soon after it.
    pub fn read(p: &PictureCtx, k: usize, beat_at: impl Fn(f64) -> f64) -> Option<Sign> {
        // a special's ribbon comes in a little before its move
        let ribbons = |who: usize| {
            let set_up = (p.rec.events.iter())
                .filter(move |e| e.kind == "setup" && e.who() == Some(who))
                .map(|e| (e.t, e.t));
            p.show.caps_ability[who].iter().map(|c| (c.t0, c.t1)).chain(set_up)
        };
        let mut leaves = STAYS.min(beat_at(p.t_ko) - AWAY);
        let mut lower = None;
        for who in [k, 1 - k] {
            for (from, to) in ribbons(who).map(|(a, z)| (beat_at(a), beat_at(z))) {
                if to < SIGN_FALLS || from > leaves + AWAY {
                    continue;
                }
                // it makes way for its fighter's own next ribbon, and for a left enemy's when it has been read
                if who == k && from > SLAM || who == 0 && from - AWAY > SLAM + ENOUGH {
                    leaves = leaves.min(from - AWAY);
                } else if who == 0 {
                    lower = Some(from);
                }
            }
        }
        (leaves > SLAM + LEAST).then_some(Sign { leaves, lower })
    }

    /// Whether it shows at beat `b`.
    pub fn shows(&self, b: f64) -> bool {
        (SIGN_FALLS..self.leaves + AWAY).contains(&b)
    }

    /// Where its upper edge is at beat `b`, and how far it hangs askew (pixels a pixel).
    fn hangs(&self, b: f64, beat: f64) -> (f64, f64) {
        let let_down = self.lower.map_or(0.0, |at| ss(at - LETS_DOWN, at, b));
        let top = TOP + LOWER * let_down;
        let out = top + HIGH + 4.0;
        if b < SIGN_TIGHT {
            let v = ramp(SIGN_FALLS, SIGN_TIGHT, b);
            return (top - out * (1.0 - v * v), 0.03 * (1.0 - v));
        }
        // it jumps in its chains, less and less, and swings out
        let t = (b - SIGN_TIGHT) * beat;
        let jump = 7.0 * dmath::exp(-8.0 * t) * dmath::sin(20.0 * t).abs();
        let askew = 0.045 * dmath::exp(-5.0 * t) * dmath::sin(21.0 * t);
        // a tug down, then up and away
        let v = (b - self.leaves) / AWAY;
        let tug = 5.0 * dmath::sin(PI * v.clamp(0.0, 0.3) / 0.3);
        let up = ramp(0.25, 1.0, v);
        (top - jump + tug - out * up * up, askew)
    }

    /// Draws it, behind the balls (their middles are `balls`).
    pub fn draw(&self, img: &mut Pic, balls: &[P2], b: f64, beat: f64) {
        let (top, askew) = self.hangs(b, beat);
        let mut dot = |x: i32, y: i32, col: V3| {
            let q = (f64::from(x) + 0.5, f64::from(y) + 0.5);
            if balls.iter().all(|&c| gap(q, c) > RIM + 1.0) {
                img.mix(x, y, col, 1.0);
            }
        };
        // whole columns shift against each other: its letters stay crisp
        let at = |x: i32| (top.round() + (askew * f64::from(x)).round()) as i32;
        for s in [-CHAINS, CHAINS] {
            for x in -5..=5 {
                for y in 0..at(s) + 4 {
                    if let Some(col) = chain(x, at(s) - y) {
                        dot(MIDDLE + s + x, y, col);
                    }
                }
            }
        }
        let glint = GLINTS
            .iter()
            .map(|g| (b - g) / GLINT)
            .find(|u| (0.0..1.0).contains(u))
            .map(|u| -HALF - 30.0 + (2.0 * HALF + 60.0) * u);
        let words = LINES.map(|w| font::text_mask(w, SIZE));
        let edges = [0, 1].map(|i| font::dilate(&words[i], 2));
        // whether one of the letters, `grown` by so much, covers a place on the sign
        let letter = |i: usize, x: i32, y: i32, grown: i32| {
            let m = if grown > 0 { &edges[i] } else { &words[i] };
            let (mx, my) = (x + words[i].w as i32 / 2 + grown, y - PAD - LINE * i as i32 + grown);
            mx >= 0 && my >= 0 && mx < m.w as i32 && my < m.h as i32 && m.row(my as usize)[mx as usize] != 0
        };
        let half = HALF as i32 + 1;
        for x in -half..=half {
            for y in -1..=HIGH as i32 {
                let Some(board) = board(f64::from(x), f64::from(y) + 0.5, glint) else {
                    continue;
                };
                let col = if let Some(i) = (0..2).find(|&i| letter(i, x, y, 0)) {
                    LETTERS[i]
                } else if (0..2).any(|i| letter(i, x, y, 2)) {
                    INK
                } else {
                    board
                };
                dot(MIDDLE + x, at(x) + y, col);
            }
        }
    }
}

/// How far (`x`, `y`) is inside the sign's edge, in pixels: its corners are cut out round.
fn inside(x: f64, y: f64) -> f64 {
    let (dx, dy) = (HALF - x.abs(), y.min(HIGH - y));
    dx.min(dy).min(dmath::hypot(dx, dy) - NOTCH)
}

/// The sign without its words: a dark edge, a brass rim, enamel. `glint`: where the light runs over it.
fn board(x: f64, y: f64, glint: Option<f64>) -> Option<V3> {
    let deep = inside(x, y);
    let lit = glint.is_some_and(|g| (x + 0.8 * y - g).abs() < 7.0);
    if deep < -1.0 {
        None
    } else if deep < 0.0 {
        Some(INK)
    } else if deep < 3.0 {
        Some(if lit {
            WHITE
        } else if y < 3.0 || deep < 1.0 {
            BRASS_LIGHT
        } else if y > HIGH - 3.0 {
            BRASS_DARK
        } else {
            BRASS
        })
    } else if deep < 4.0 {
        Some(INK)
    } else {
        let k = usize::from(y > 0.3 * HIGH) + usize::from(y > 0.72 * HIGH);
        Some(if lit { mix(ENAMEL[k], WHITE, 0.28) } else { ENAMEL[k] })
    }
}

/// A chain, `x` pixels from its middle and `up` over the sign's edge: the ring that holds the sign, and links by turns broad
/// and edge on.
fn chain(x: i32, up: i32) -> Option<V3> {
    const LINK: i32 = 8;
    let x = f64::from(x);
    let r = dmath::hypot(x, f64::from(up) - 1.0);
    if r < 5.0 {
        return Some(if (1.6..4.0).contains(&r) { BRASS } else { INK });
    }
    let v = f64::from((up - 5).rem_euclid(2 * LINK)) + 0.5 - f64::from(LINK);
    // from the middle of the broad link, which reaches over the ends of the thin ones
    let r = dmath::hypot(x / 3.6, v / 6.0);
    if r < 1.0 {
        let hole = dmath::hypot(x / 1.5, v / 3.6) < 1.0;
        return Some(if hole || r > 0.8 { INK } else { BRASS });
    }
    match x.abs() as i32 {
        0 => Some(BRASS_LIGHT),
        1 => Some(BRASS_DARK),
        2 => Some(INK),
        _ => None,
    }
}
