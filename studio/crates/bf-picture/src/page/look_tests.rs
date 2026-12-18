//! The new look's tests (the Bar Fight look plan): the page lit by its mood as look spike 2 measured it, the pool
//! following the camera, the mood's vignette, and the frame's emitters lighting the page. They pin relations between
//! regions and colour families, never one PC's pixels.

use std::sync::Arc;

use bf_barfight::page::{PAGE_H, PAGE_W};

use super::camera::{WHOLE, to_page, to_screen};
use super::lit::{Emitter, World};
use super::tests::{MATCHES, art, luma};
use super::{BarArt, BarPicture, Draw, MOOD, MOOD_A, MOOD_B, Mood};
use crate::config::{H, W};
use crate::img::{Img, Rgb8};

/// The sample's `k`th match at 30 fps, lit by `mood`.
fn picture_in(k: usize, mood: Mood) -> BarPicture {
    BarPicture::new(Arc::new(MATCHES[k].clone()), BarArt { mood, ..art(30) })
}

/// The picture time just before the match's first turn aims: the balls standing on the page, bare but for its printed
/// cover.
fn first_aim(pic: &BarPicture) -> f64 {
    pic.record()
        .turns
        .first()
        .map_or(pic.record().clock.bar, |turn| turn.t_aim)
        - 1e-3
}

/// The page through the whole-page view just before the first turn aims.
fn before_first_aim(pic: &BarPicture) -> Rgb8 {
    pic.draw(first_aim(pic), WHOLE).0
}

/// How a frame lights the page: the median and the 90th percentile of the luma, and the share of pixels with a
/// channel at 254 or more.
#[derive(Debug)]
struct Stats {
    median: f64,
    p90: f64,
    clipped: f64,
}

/// [`Stats`] of the screen pixels of `img` whose middles lie on the page's rectangle through `view`, below row 190.
fn page_stats(img: &Rgb8, view: (f64, f64, f64)) -> Stats {
    let (mut lumas, mut clipped) = (Vec::new(), 0);
    for y in 190..H {
        for x in 0..W {
            let (px, py) = to_page(view, x as f64 + 0.5, y as f64 + 0.5);
            if (0.0..PAGE_W).contains(&px) && (0.0..PAGE_H).contains(&py) {
                let c = img.px(x, y);
                lumas.push(luma(c));
                clipped += usize::from(c.iter().any(|&v| v >= 254));
            }
        }
    }
    assert!(lumas.len() > 1000, "{} pixels of the page below row 190", lumas.len());
    let n = clipped as f64 / lumas.len() as f64;
    lumas.sort_by(f64::total_cmp);
    Stats {
        median: lumas[lumas.len() / 2],
        p90: lumas[lumas.len() * 9 / 10],
        clipped: n,
    }
}

#[test]
fn the_page_is_lit_as_the_spike_measured() {
    // look-spike2 section 2, at the whole page just before the first aim. B's median reaches down past the note's 100
    // to 165, which its stills nearer the spot show: at the whole page B's spot lights only the page's middle, and the
    // spike's own whole-page still (B_a, 23.5 s) has a median of 77.5 below row 190
    for (mood, median, p90, clipped) in [
        (MOOD_B, 55.0..=175.0, 205.0, 0.04),
        (MOOD_A, 165.0..=205.0, 225.0, 0.09),
    ] {
        for k in [0, 3, 13] {
            let s = page_stats(&before_first_aim(&picture_in(k, mood)), WHOLE);
            assert!(
                median.contains(&s.median) && s.p90 <= p90 && s.clipped <= clipped,
                "{} {k}: {s:?}",
                mood.tag
            );
        }
    }
}

/// The paper within 20 pixels of the screen's middle (its pixels the printed page shows as paper, not ink), lit by
/// `mood` through `view`: its mean luma.
fn paper_round_the_middle(mood: Mood, view: (f64, f64, f64)) -> f64 {
    let pic = picture_in(0, mood);
    let (img, _) = pic.draw(first_aim(&pic), view);
    let printed = pic.paper.view(view);
    let (mut sum, mut n) = (0.0, 0);
    for y in 300..340 {
        for x in 160..200 {
            let (dx, dy) = (x as f64 + 0.5 - 180.0, y as f64 + 0.5 - 320.0);
            if dx * dx + dy * dy <= 20.0 * 20.0 && luma(printed.px(x, y)) > 200.0 {
                sum += luma(img.px(x, y));
                n += 1;
            }
        }
    }
    assert!(n > 400, "{n} pixels of paper round the middle");
    sum / f64::from(n)
}

#[test]
fn the_pool_follows_the_view() {
    // view (560, 320, 1.0): the paper within 20 px of the screen's middle is >= 30 levels brighter under MOOD_B
    // than under Mood { follow: 0.0, ..MOOD_B }
    let view = (560.0, 320.0, 1.0);
    let follows = paper_round_the_middle(MOOD_B, view);
    let stays = paper_round_the_middle(Mood { follow: 0.0, ..MOOD_B }, view);
    assert!(
        follows >= stays + 30.0,
        "the paper at the view's middle: {follows:.1} with the pool following, {stays:.1} with it on the page's middle"
    );
}

#[test]
fn the_vignette_follows_the_mood() {
    // view (360, 320, 1.0) drawn with MOOD_A and with Mood { vig: 0.58, ..MOOD_A }: the middle 40 x 40 px agree
    // within one level; the two bottom corners' 40 x 40 px (rows 560..600) are at least 5 % darker with 0.58
    let view = (360.0, 320.0, 1.0);
    let draw = |mood: Mood| {
        let pic = picture_in(0, mood);
        pic.draw(first_aim(&pic), view).0
    };
    let (gentle, strong) = (draw(MOOD_A), draw(Mood { vig: 0.58, ..MOOD_A }));
    for y in 300..340 {
        for x in 160..200 {
            let (a, b) = (gentle.px(x, y), strong.px(x, y));
            assert!(
                a.iter().zip(b).all(|(&u, &v)| u.abs_diff(v) <= 1),
                "the middle at ({x}, {y}): {a:?} and {b:?}"
            );
        }
    }
    for (x0, x1) in [(0, 40), (W - 40, W)] {
        let sum = |img: &Rgb8| -> f64 {
            (560..600)
                .flat_map(|y| (x0..x1).map(move |x| (x, y)))
                .map(|(x, y)| luma(img.px(x, y)))
                .sum()
        };
        let (a, b) = (sum(&gentle), sum(&strong));
        assert!(b <= 0.95 * a, "the bottom corner from {x0}: {b:.0} against {a:.0}");
    }
}

/// Whether the page point (`x`, `y`) has bare paper round it within `r` on `printed`, the page as printed through
/// `view`: every pixel there the paper, at most a faint fibre on it (no staff line, clef or note).
fn bare(printed: &Rgb8, view: (f64, f64, f64), x: f64, y: f64, r: f64) -> bool {
    let (cx, cy) = to_screen(view, x, y);
    let reach = r * view.2;
    let (x0, x1) = (
        (cx - reach).floor().max(0.0) as usize,
        ((cx + reach).ceil() as usize).min(W),
    );
    let (y0, y1) = (
        (cy - reach).floor().max(0.0) as usize,
        ((cy + reach).ceil() as usize).min(H),
    );
    x1 > x0 && y1 > y0 && (y0..y1).all(|sy| (x0..x1).all(|sx| luma(printed.px(sx, sy)) >= 215.0))
}

#[test]
fn an_emitter_lights_the_page() {
    // World::backdrop into an Img<f32>, with and without one Emitter { at: [x, y, 38.0], rgb: [0.5, 0.4, 0.3],
    // r: 45.0 } over bare paper: the paper within 10 units of (x, y) rises by >= 20 levels; a 10 x 10 patch
    // 300 units away by < 2 on average
    let pic = picture_in(0, MOOD);
    let p = first_aim(&pic);
    // a spot on bare paper, with bare paper 300 units below it too; the view a pixel a unit, both on the screen
    let (x, y, view) = (0..27)
        .flat_map(|i| (0..30).map(move |j| (60.0 + 22.0 * f64::from(i), 20.0 + 10.0 * f64::from(j))))
        .find_map(|(x, y)| {
            let view = (x, y + 150.0, 1.0);
            let printed = pic.paper.view(view);
            (bare(&printed, view, x, y, 12.0) && bare(&printed, view, x, y + 300.0, 8.0)).then_some((x, y, view))
        })
        .expect("a spot on bare paper with bare paper 300 units below it");
    let d = Draw { pic: &pic, p, view };
    let backdrop = |emitters: Vec<Emitter>| {
        let mut w = World::new(&d, None);
        w.emitters = emitters;
        let mut arr: Img<f32> = Img::new(W, H, 3);
        w.backdrop(&mut arr);
        arr
    };
    let dark = backdrop(Vec::new());
    let lit = backdrop(vec![Emitter {
        at: [x, y, 38.0],
        rgb: [0.5, 0.4, 0.3],
        r: 45.0,
    }]);
    let luma32 = |a: &Img<f32>, sx: usize, sy: usize| {
        let c = a.px(sx, sy);
        0.299 * f64::from(c[0]) + 0.587 * f64::from(c[1]) + 0.114 * f64::from(c[2])
    };
    // the paper within 10 units of its foot
    let (cx, cy) = to_screen(view, x, y);
    let mut near = 0;
    for sy in (cy - 11.0) as usize..=(cy + 11.0) as usize {
        for sx in (cx - 11.0) as usize..=(cx + 11.0) as usize {
            let (px, py) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
            if (px - x) * (px - x) + (py - y) * (py - y) <= 10.0 * 10.0 {
                let rise = luma32(&lit, sx, sy) - luma32(&dark, sx, sy);
                assert!(rise >= 20.0, "({px:.1}, {py:.1}) rises by {rise:.1}");
                near += 1;
            }
        }
    }
    assert!(near > 250, "{near} pixels within 10 units");
    // a patch 300 units away
    let (fx, fy) = to_screen(view, x, y + 300.0);
    let (fx, fy) = (fx as usize - 5, fy as usize - 5);
    let far: f64 = (fy..fy + 10)
        .flat_map(|sy| (fx..fx + 10).map(move |sx| (sx, sy)))
        .map(|(sx, sy)| luma32(&lit, sx, sy) - luma32(&dark, sx, sy))
        .sum::<f64>()
        / 100.0;
    assert!(far < 2.0, "300 units away the paper rises by {far:.2} on average");
}
