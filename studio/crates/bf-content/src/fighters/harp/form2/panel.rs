//! The seal on the VS card: it lies on an ice floe in its fighter's corner, nose up, and holds the card's big ball there.

use bf_picture::config::{H, W};
use bf_picture::img::{Img, RgbF};
use bf_picture::title::layout::Layout;

use super::acts;
use super::canvas::{Canvas, P2, Rgb};
use super::{INK, seal};

/// How big it is, for the card's ball: a ball of the ring is [`super::RP`] pixels.
const SIZE: f64 = 1.45;
/// How many fish it has had already.
const FISH: f64 = 3.0;
const TOP: Rgb = [214, 238, 250];
const SHINE: Rgb = [244, 252, 255];
const FACE: Rgb = [126, 176, 214];
const DEEP: Rgb = [84, 134, 184];

/// A floe: a flat top round `c`, and the edge that faces us.
fn floe(cv: &mut Canvas, c: P2, rx: f64, ry: f64) {
    // its corners, clockwise from the left, as parts of its two half axes
    const RIM: [P2; 9] = [
        (-1.0, 0.1),
        (-0.8, -0.62),
        (-0.24, -0.94),
        (0.42, -0.86),
        (0.9, -0.44),
        (1.0, 0.22),
        (0.62, 0.8),
        (-0.08, 1.0),
        (-0.72, 0.74),
    ];
    let rim = |k: f64, dy: f64| RIM.map(|p| (c.0 + k * rx * p.0, c.1 + k * ry * p.1 + dy));
    let mut ice = Canvas::screen();
    for dy in (1..=11).rev() {
        ice.poly(&rim(1.0, f64::from(dy)), if dy > 7 { DEEP } else { FACE });
    }
    ice.poly(&rim(1.0, 0.0), TOP);
    for (x, y, long) in [
        (-0.6, 0.3, 26.0),
        (-0.36, 0.5, 14.0),
        (0.36, 0.42, 30.0),
        (0.62, 0.12, 14.0),
    ] {
        let q = (c.0 + x * rx, c.1 + y * ry);
        ice.line(q, (q.0 + long, q.1 - 0.45 * long), 2.0, SHINE);
    }
    ice.outline(INK);
    cv.stamp(&ice);
}

/// Panel `side`'s seal: a picture over the whole card and its opacity.
pub(in crate::fighters::harp) fn deco(side: usize, card: &Layout) -> (RgbF, Img<f64>) {
    let ball = card.balls[side];
    // it looks into the card
    let way = if side == 0 { 1.0 } else { -1.0 };
    let act = acts::rest(0.0, acts::fat_of(FISH), acts::yaw_along((way, 0.0)));
    let nose = act.places().nose;
    let tip = (ball.cx - 7.0 * way, ball.cy + ball.r - 3.0);
    let at = (tip.0 - SIZE * nose.0, tip.1 - SIZE * nose.1);
    let mut cv = Canvas::screen();
    floe(&mut cv, (at.0 - 26.0 * way, at.1 + 2.0), 104.0, 24.0);
    act.draw(&mut cv, at, SIZE);
    seal::fish(
        &mut cv,
        (at.0 + 44.0 * way, at.1 + 9.0),
        if side == 0 { 0.2 } else { 2.9 },
        24.0,
        99.0,
    );
    let mut pic = RgbF::new(W, H, 3);
    let mut op: Img<f64> = Img::new(W, H, 1);
    cv.each(|x, y, col| {
        if let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y))
            && x < W
            && y < H
        {
            pic.px_mut(x, y).copy_from_slice(&col.map(f64::from));
            op.px_mut(x, y)[0] = 1.0;
        }
    });
    (pic, op)
}

#[cfg(test)]
mod tests {
    use bf_picture::title::layout::Layout;

    /// The card has the seal from the second form on, on both sides, right under its ball.
    #[test]
    fn the_seal_holds_up_the_cards_ball() {
        let card = Layout::plain("HARP", "HARP");
        let mut look = crate::fighters::look_for("HARP");
        look.form(1);
        assert!(look.title_deco(0, &card).is_none());
        look.form(2);
        for side in 0..2 {
            let (_, op) = look.title_deco(side, &card).expect("a seal");
            let b = card.balls[side];
            let under = |dy: f64| (0..op.w).any(|x| op.px(x, (b.cy + b.r + dy) as usize)[0] > 0.0);
            assert!(under(6.0), "side {side}: a head under the ball");
            assert!(!under(-12.0), "side {side}: nothing beside the ball");
        }
    }
}
