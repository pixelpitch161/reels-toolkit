//! The moth on the VS card: its wings behind its big ball, its head over it, and in its eyes a lamp. It does not look at the enemy.

use bf_picture::img::Img;

use super::body::{Body, Held};
use super::kit::GLOW;

/// How big it is beside its ball: on the card the ball is the big one.
const SMALL: f64 = 0.6;

/// What the ball of side `side` wears, for a ball of `r` pixels: behind it, and in front.
pub(super) fn worn(side: usize, r: f64) -> [Img<u8>; 2] {
    let half = (2.7 * r).ceil();
    let c = (half, half);
    // up between the words, away from the card's edge
    let lean = if side == 0 { 0.5 } else { -0.4 };
    let body = |c, r, head: f64| Body {
        c,
        r,
        held: Held {
            feel: 1.0,
            head,
            rot: 0.5 * lean,
            look: (0.0, -2.0),
            ..Held::default()
        },
        lag: (0.0, 0.0),
        torn: 0,
        scarf: 0,
        frizz: 0.0,
        shine: Some(GLOW[2]),
    };
    let wings = body(c, 0.92 * r, lean).back().picture(c, half as usize);
    // (the head goes round a smaller ball, low enough to look out from under its name)
    let k = SMALL * r;
    let d = (bf_core::dmath::sin(lean), -bf_core::dmath::cos(lean));
    let at = (c.0 + (r - k) * d.0, c.1 + (r - k) * d.1 + 0.42 * r);
    let front = body(at, k, lean).front(0.0);
    [wings, front.picture(c, half as usize)]
}
