//! The empty page (design 8.2): the page a Bar Fight is fought on, before its first turn, as the desk's Page row shows
//! it over its Cover and Mix sliders. It is the page as printed ([`super::paper`]: the paper, the staves, the cover in
//! ink), all of it, at half its size, and each side's balls on their spots: plain discs of the side's colour, edged in
//! ink.
//!
//! It is drawn from the seed and the settings alone, as the match draws its page (`bf_barfight::page`: the spots, then
//! the cover, from the seed's generator), so it is the page of the match the seed plays, without playing it.

use bf_barfight::page::{BALL_R, PAGE_H, PAGE_W, cover_pieces, spots};
use bf_core::fightfile::BarSettings;
use bf_core::rng::Generator;

use super::camera::{WHOLE, to_screen};
use super::paper::{INK, Paper};
use crate::img::{Img, Rgb8};

/// The empty page's size: the whole page ([`WHOLE`]), 360 by 196.
pub const SIZE: (usize, usize) = ((PAGE_W * WHOLE.2) as usize, (PAGE_H * WHOLE.2) as usize);
/// The ink round a ball, in pixels.
const EDGE: f64 = 1.25;

/// The page of the match with the seed `seed` and the settings `bar`, before its first turn, [`SIZE`] big: the page as
/// printed, with each ball a disc of its side's colour (`colors`, side A's first) on its spot, edged in ink.
pub fn empty_page(seed: u64, bar: &BarSettings, colors: [[u8; 3]; 2]) -> Rgb8 {
    let mut rng = Generator::new(seed);
    let balls = spots(bar.balls, &mut rng);
    let cover = cover_pieces(bar.cover, bar.mix, &balls, &mut rng);
    let stand: Vec<(f64, f64)> = balls.iter().map(|b| (b.x, b.y)).collect();
    let frame = Paper::new(seed, &cover, &stand, true, None).view(WHOLE);
    // the page's rows of the frame, the desk above and below it left out
    let (_, top) = to_screen(WHOLE, 0.0, 0.0);
    let (w, h) = SIZE;
    let first = (top.max(0.0) as usize).min(frame.h - h);
    let mut img = Img::from_vec(w, h, 3, frame.data[first * w * 3..(first + h) * w * 3].to_vec());
    let r = BALL_R * WHOLE.2;
    for ball in &balls {
        let (x, y) = to_screen(WHOLE, ball.x, ball.y);
        let c = (x, y - first as f64);
        disc(&mut img, c, r, INK);
        disc(&mut img, c, r - EDGE, colors[ball.side.index()]);
    }
    img
}

/// A disc of radius `r` round the pixel point `c` in `color`, its edge smoothed over a pixel.
fn disc(img: &mut Rgb8, c: (f64, f64), r: f64, color: [u8; 3]) {
    if !(c.0.is_finite() && c.1.is_finite() && r > 0.0) {
        return;
    }
    let span = |mid: f64, len: usize| {
        let from = (mid - r - 1.0).floor().clamp(0.0, len as f64) as usize;
        let to = (mid + r + 1.0).ceil().clamp(0.0, len as f64) as usize;
        from..to
    };
    for y in span(c.1, img.h) {
        for x in span(c.0, img.w) {
            let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
            let a = (r + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0.0, 1.0);
            if a > 0.0 {
                for (v, &want) in img.px_mut(x, y).iter_mut().zip(&color) {
                    *v = (f64::from(*v) + (f64::from(want) - f64::from(*v)) * a).round() as u8;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bf_barfight::kit::kit;
    use bf_barfight::time::clock_at;
    use bf_barfight::{Setup, run};

    use super::*;

    /// Two light colours, far from the ink.
    const COLORS: [[u8; 3]; 2] = [[250, 200, 60], [120, 220, 250]];

    fn luma(c: &[u8]) -> f64 {
        0.299 * f64::from(c[0]) + 0.587 * f64::from(c[1]) + 0.114 * f64::from(c[2])
    }

    /// The match of FLUTE against TROMBONE with `bar` from `seed`, at 26 bars.
    fn played(bar: BarSettings, seed: u64) -> bf_barfight::Match {
        let (a, b) = (kit("FLUTE").expect("FLUTE"), kit("TROMBONE").expect("TROMBONE"));
        let setup = Setup {
            names: [a.fighter.to_string(), b.fighter.to_string()],
            kits: [a, b],
            bar,
            clock: clock_at(104.0),
            handicap: [1.0, 1.0],
            dmg_scale: 1.0,
            seed,
        };
        run(&setup, false)
    }

    /// The empty page is the page the seed's match is fought on: its paper and cover as the video prints them (the
    /// whole page), with every ball of the match on its spot in its side's colour, and the paper
    /// untouched away from the balls.
    #[test]
    fn the_empty_page_is_the_matchs_page() {
        for (bar, seed) in [
            (BarSettings::DEFAULT, 7),
            (
                BarSettings {
                    balls: 1,
                    cover: 0.0,
                    mix: 0.0,
                },
                31,
            ),
            (
                BarSettings {
                    balls: 4,
                    cover: 1.0,
                    mix: 1.0,
                },
                1234,
            ),
        ] {
            let m = played(bar, seed);
            let page = empty_page(seed, &bar, COLORS);
            assert_eq!((page.w, page.h, page.c), (360, 196, 3));
            assert_eq!(m.balls.len(), 2 * usize::from(bar.balls));
            let stand: Vec<(f64, f64)> = m.balls.iter().map(|b| (b.x, b.y)).collect();
            let printed = Paper::new(seed, &m.cover, &stand, true, None).view(WHOLE);
            // (the page in the middle of that frame, the desk over it and under it)
            let above = (printed.h - page.h) / 2;
            let near_a_ball = |x: f64, y: f64| {
                (m.balls.iter())
                    .any(|b| (b.x - x) * (b.x - x) + (b.y - y) * (b.y - y) <= (BALL_R + 4.0) * (BALL_R + 4.0))
            };
            for y in 0..page.h {
                for x in 0..page.w {
                    // the page point under this pixel's middle
                    let (px, py) = (2.0 * (x as f64 + 0.5), 2.0 * (y as f64 + 0.5));
                    if !near_a_ball(px, py) {
                        assert_eq!(page.px(x, y), printed.px(x, y + above), "the page at ({x}, {y})");
                    }
                }
            }
            for ball in &m.balls {
                let (x, y) = ((ball.x / 2.0) as usize, (ball.y / 2.0) as usize);
                let want = COLORS[ball.side.index()];
                assert_eq!(page.px(x, y), want, "the ball at ({}, {})", ball.x, ball.y);
                // its edge is ink: out along its radius, a pixel at least half ink before the paper
                let rim = (x + 9..=x + 12)
                    .map(|x| luma(page.px(x, y)))
                    .fold(f64::INFINITY, f64::min);
                assert!(
                    rim < 100.0,
                    "the ball at ({}, {}): its rim's darkest luma {rim}",
                    ball.x,
                    ball.y
                );
            }
        }
    }

    /// More cover inks more of the page: the cover's two ends and the middle, on one seed.
    #[test]
    fn more_cover_inks_more() {
        let inked = |cover: f64| {
            let page = empty_page(
                5,
                &BarSettings {
                    cover,
                    ..BarSettings::DEFAULT
                },
                COLORS,
            );
            page.data.chunks(3).filter(|p| p.iter().all(|&v| v < 90)).count()
        };
        let (few, half, lots) = (inked(0.0), inked(0.5), inked(1.0));
        assert!(few < half && half < lots, "{few} {half} {lots}");
    }
}
