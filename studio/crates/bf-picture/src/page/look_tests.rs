//! The new look's tests (the Bar Fight look plan): the page lit by its mood as look spike 2 measured it, the pool
//! following the camera, the mood's vignette, the frame's emitters lighting the page, a fresh bite's ember, the
//! cover standing in relief (its bevel lit from the key, its shadows cast away from it, written cover rising on its
//! time, at any cover, the same on any thread), the floating balls (drawn no smaller than the floor, their shadows
//! cast away from the key and held close under them, the numbers standing on them), and the shots in light (each
//! fighter's own shape, a dark or a pale side's too, the heads lighting the page, the hits' sparks, the mood's glow_k
//! applied once). They pin relations between regions and colour families, never one PC's pixels.

use std::sync::Arc;

use bf_barfight::kit::kit;
use bf_barfight::page::{BALL_R, CoverPiece, PAGE_H, PAGE_W, PieceKind};
use bf_barfight::{Match, Play, Side, Turn, flight};
use bf_core::dmath;
use bf_core::fightfile::BarSettings;

use super::balls::{self, drawn_r};
use super::bites::{Bites, EMBER_S, ember};
use super::camera::{WHOLE, Z_KO, to_page, to_screen};
use super::hud::number_foot;
use super::lit::{BURN, Emitter, HB, World};
use super::relief::Relief;
use super::shots::{fly, sparks};
use super::tests::{MATCHES, art, luma, name, picture_of, play_with};
use super::{BarArt, BarPicture, Draw, MOOD, MOOD_A, MOOD_B, Mood, cam_at, paper, picture_time, shot_look, shot_pos};
use crate::config::{H, W};
use crate::img::{Img, Rgb8};

/// The sample's `k`th match at 30 fps, lit by `mood`.
fn picture_in(k: usize, mood: Mood) -> BarPicture {
    picture_of(Arc::new(MATCHES[k].clone()), BarArt { mood, ..art(30) })
}

/// The picture time just before the match's first turn aims: the page bare but for its printed cover, the balls still
/// flying to it from the line-up card (they land as the turn aims, [`landed`]).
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

/// The channel of `c` that is largest (the first of two as large).
fn top(c: [f64; 3]) -> usize {
    (0..3).fold(0, |k, j| if c[j] > c[k] { j } else { k })
}

#[test]
fn a_fresh_bite_glows_in_its_shooters_colour() {
    // on a bite's rim: ember at t + 0.1 s is > 0, its largest channel the shooter colour's largest; at t + 0.9 s and
    // later it is [0.0; 3] (and before the bite)
    let colors = art(30).colors.map(|c| c.map(f64::from));
    let mut rims = 0;
    for m in MATCHES.iter() {
        for b in Bites::new(m).done(f64::INFINITY) {
            let col = colors[b.side.index()];
            for k in 0..8 {
                let a = f64::from(k) * dmath::TAU / 8.0;
                let (ux, uy) = (dmath::cos(a), dmath::sin(a));
                // along a ray from its middle the edge's radius stays: the rim lies where the edge is 0
                let off = b.edge(b.x + b.r * ux, b.y + b.r * uy);
                let (x, y) = (b.x + (b.r - off) * ux, b.y + (b.r - off) * uy);
                assert!(b.edge(x, y).abs() < 1e-6, "({x}, {y}): {}", b.edge(x, y));
                let glow = ember(b, x, y, b.t + 0.1, col);
                assert!(
                    glow.iter().all(|&v| v > 0.0) && top(glow) == top(col),
                    "the rim at ({x:.1}, {y:.1}) glows {glow:?} for {col:?}"
                );
                for p in [b.t + EMBER_S, b.t + 1.5, b.t + 30.0, b.t - 0.05] {
                    assert_eq!(ember(b, x, y, p, col), [0.0; 3], "the rim at ({x:.1}, {y:.1}) at {p}");
                }
                rims += 1;
            }
        }
    }
    assert!(rims > 1000, "{rims} rim points");
    // and the lit page glows there: a bite that lands alone, far from all else that comes on the page for a second, its
    // rim in the backdrop a tenth of a second on against just after its ember is out, the view a pixel a unit on its
    // middle
    let (mut tried, mut rose) = (0, 0);
    for k in 0..MATCHES.len() {
        let m = &MATCHES[k];
        let pic = picture_in(k, MOOD);
        let bites: Vec<_> = Bites::new(m).done(f64::INFINITY).cloned().collect();
        for b in &bites {
            let (t0, t1) = (b.t - 0.01, b.t + 1.0);
            let far = |x: f64, y: f64, r: f64| (x - b.x) * (x - b.x) + (y - b.y) * (y - b.y) > r * r;
            let quiet = bites
                .iter()
                .filter(|o| (t0..=t1).contains(&o.t) && !std::ptr::eq(*o, b))
                .all(|o| far(o.x, o.y, b.r + o.r + 40.0))
                && (m.turns.iter().flat_map(|turn| &turn.writes))
                    .filter(|w| (t0 - m.clock.bar / 8.0..=t1).contains(&w.t))
                    .all(|w| far(w.piece.x, w.piece.y, b.r + super::paper::reach(&w.piece) + 10.0))
                && (m.turns.iter().flat_map(|turn| &turn.marks))
                    .filter(|mk| (t0..=t1).contains(&mk.t))
                    .all(|mk| far(mk.x, mk.y, b.r + 1.4 * mk.r + 10.0))
                && (40.0..PAGE_W - 40.0).contains(&b.x)
                && (40.0..PAGE_H - 40.0).contains(&b.y);
            if !quiet {
                continue;
            }
            tried += 1;
            let view = (b.x, b.y, 1.0);
            let backdrop = |p: f64| {
                let d = Draw { pic: &pic, p, view };
                let mut arr: Img<f32> = Img::new(W, H, 3);
                World::new(&d, None).backdrop(&mut arr);
                arr
            };
            let (fresh, out) = (backdrop(b.t + 0.1), backdrop(b.t + EMBER_S + 0.05));
            let col = colors[b.side.index()];
            let (mut sum, mut n) = ([0.0; 3], 0);
            let reach = (1.2 * b.r + 2.0) as usize;
            for sy in 320 - reach..=320 + reach {
                for sx in 180 - reach..=180 + reach {
                    let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
                    if b.edge(x, y).abs() < 1.0 {
                        let (f, o) = (fresh.px(sx, sy), out.px(sx, sy));
                        for c in 0..3 {
                            sum[c] += f64::from(f[c]) - f64::from(o[c]);
                        }
                        n += 1;
                    }
                }
            }
            assert!(n > 20, "{n} rim pixels");
            let rise = sum.map(|v| v / f64::from(n));
            assert!(
                top(rise) == top(col) && rise[top(col)] >= 60.0,
                "the rim of the bite at ({:.1}, {:.1}) rises by {rise:?} for {col:?}",
                b.x,
                b.y
            );
            rose += 1;
            if rose >= 6 {
                break;
            }
        }
        if rose >= 6 {
            break;
        }
    }
    assert!(rose >= 6, "{rose} of {tried} lone bites glow on the lit page");
}

/// The whole page, as a rectangle (page units): left, top, right and bottom.
const PAGE: [f64; 4] = [0.0, 0.0, PAGE_W, PAGE_H];

/// The middle of a piece of cover: a note head's anchor, a big note's head (34 its size below its anchor).
fn middle(piece: &CoverPiece) -> (f64, f64) {
    match piece.kind {
        PieceKind::NoteHead => (piece.x, piece.y),
        PieceKind::BigNote => (piece.x, piece.y + 34.0 * piece.s),
    }
}

/// Whether the page point (`x`, `y`) lies `r` units or more outside the piece: no point within `r` of it (on a grid of
/// half a unit) is inside it.
fn clear_of(piece: &CoverPiece, x: f64, y: f64, r: f64) -> bool {
    let (dx, dy) = (x - piece.x, y - piece.y);
    let far = paper::reach(piece) + r;
    if dx * dx + dy * dy > far * far {
        return true;
    }
    let n = (2.0 * r) as i32;
    (-n..=n).all(|i| {
        (-n..=n).all(|j| {
            let (ox, oy) = (f64::from(i) / 2.0, f64::from(j) / 2.0);
            ox * ox + oy * oy > r * r || !piece.contains(x + ox, y + oy)
        })
    })
}

/// The first hit that popped each ball of the match, its time: as the balls' lives keep it.
fn pops(m: &Match) -> Vec<Option<f64>> {
    let mut pops = vec![None; m.balls.len()];
    for h in m.turns.iter().flat_map(|turn| &turn.hits).filter(|h| h.popped) {
        pops[h.ball].get_or_insert(h.t);
    }
    pops
}

/// Whether the page point (`x`, `y`) lies `r` units or more outside every rest standing at the picture's time `p` (a
/// popped ball's, from half a beat after its pop): outside a circle round its spot as big as its glyph and a stroke.
fn clear_of_rests(m: &Match, p: f64, x: f64, y: f64, r: f64) -> bool {
    let half = m.clock.bar / 8.0;
    (m.balls.iter().zip(pops(m))).all(|(b, pop)| {
        let far = 0.8 * BALL_R * 1.1 + r;
        pop.is_none_or(|t| p < t + half) || (b.x - x) * (b.x - x) + (b.y - y) * (b.y - y) > far * far
    })
}

/// The unit vector toward (`x`, `y`).
fn unit(x: f64, y: f64) -> (f64, f64) {
    let n = (x * x + y * y).sqrt().max(1e-9);
    (x / n, y / n)
}

/// The mean of `v`.
fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

#[test]
fn the_cover_stands_up() {
    // each match at its first aim: height >= 0.8 at its first NoteHead's middle, 0.0 at 6 units outside every piece
    let (mut heads, mut off) = (0, 0);
    for m in MATCHES.iter() {
        let p = m.turns.first().map_or(m.clock.bar, |turn| turn.t_aim) - 1e-3;
        let f = Relief::new(m, &Bites::new(m)).at(p, PAGE);
        if let Some(head) = m.cover.iter().find(|piece| piece.kind == PieceKind::NoteHead) {
            let h = f.height(head.x, head.y);
            assert!(
                h >= 0.8,
                "{}: the note head at ({:.1}, {:.1}) stands {h:.3}",
                name(m),
                head.x,
                head.y
            );
            heads += 1;
        }
        for i in 0..144 {
            for j in 0..128 {
                let (x, y) = (2.5 + 5.0 * f64::from(i), 2.5 + 5.0 * f64::from(j));
                if m.cover.iter().all(|piece| clear_of(piece, x, y, 6.0)) {
                    let h = f.height(x, y);
                    assert!(h == 0.0, "{}: ({x:.1}, {y:.1}), off the cover, stands {h}", name(m));
                    off += 1;
                }
            }
        }
    }
    assert!(
        heads > 10 && off > 100_000,
        "{heads} note heads, {off} points off the cover"
    );
}

/// The sample's lone note heads, each with its match: no other piece printed within 12 units of its reach, no ball
/// within 16 units of a ball's reach of it, and 60 units or more inside the page's edge.
fn lone_heads() -> Vec<(usize, CoverPiece)> {
    let mut out = Vec::new();
    for (k, m) in MATCHES.iter().enumerate() {
        for head in m.cover.iter().filter(|piece| piece.kind == PieceKind::NoteHead) {
            let r = paper::reach(head);
            let apart = |x: f64, y: f64, d: f64| (x - head.x) * (x - head.x) + (y - head.y) * (y - head.y) > d * d;
            let lone = (m.cover.iter())
                .filter(|o| !std::ptr::eq(*o, head))
                .all(|o| apart(o.x, o.y, r + paper::reach(o) + 12.0))
                && m.balls.iter().all(|b| apart(b.x, b.y, r + 1.6 * BALL_R + 16.0))
                && (60.0..PAGE_W - 60.0).contains(&head.x)
                && (60.0..PAGE_H - 60.0).contains(&head.y);
            if lone {
                out.push((k, *head));
            }
        }
    }
    out
}

#[test]
fn the_bevel_faces_the_key() {
    // a lone note head at z 1.8, mood B: its half toward the key (up and left) is brighter than its far half, and the
    // bevel's highlight is on that half. The highlight is a thin arc and the top is lit evenly, so the halves' means
    // differ by 5 to 6 levels of luma on these heads, as on the spike's stills (4 or more here); the bevel's brightest
    // pixel toward the key is 60 or more over the far half's on them (40 or more here)
    let heads = lone_heads();
    let mut seen = 0;
    for (k, head) in heads.iter().take(6) {
        let pic = picture_in(*k, MOOD_B);
        let p = first_aim(&pic);
        let view = (head.x, head.y, 1.8);
        let img = pic.draw(p, view).0;
        let key = World::new(&Draw { pic: &pic, p, view }, None).key;
        let (kx, ky) = unit(key[0] - head.x, key[1] - head.y);
        assert!(
            kx < 0.0 && ky < 0.0,
            "the key at {key:?} is not up and left of the head"
        );
        let f = pic.scene.relief.at(p, PAGE);
        let (mut near, mut far) = (Vec::new(), Vec::new());
        let mut bevel = [0.0_f64; 2];
        let (cx, cy) = to_screen(view, head.x, head.y);
        let reach = paper::reach(head) * view.2;
        for sy in (cy - reach) as usize..=(cy + reach) as usize {
            for sx in (cx - reach) as usize..=(cx + reach) as usize {
                let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
                if !(head.contains(x, y) && f.ink(x, y)) {
                    continue;
                }
                let l = luma(img.px(sx, sy));
                let toward = (x - head.x) * kx + (y - head.y) * ky > 0.0;
                if toward {
                    near.push(l);
                } else {
                    far.push(l);
                }
                if f.height(x, y) < 0.999 {
                    let b = &mut bevel[usize::from(!toward)];
                    *b = b.max(l);
                }
            }
        }
        assert!(
            near.len() > 200 && far.len() > 200,
            "{} and {} pixels",
            near.len(),
            far.len()
        );
        let (lit, dim) = (mean(&near), mean(&far));
        let at = format!("{}: the head at ({:.1}, {:.1})", name(&MATCHES[*k]), head.x, head.y);
        assert!(
            lit >= dim + 4.0,
            "{at}: its half toward the key {lit:.1}, its far half {dim:.1}"
        );
        assert!(
            bevel[0] >= bevel[1] + 40.0,
            "{at}: its bevel's brightest toward the key {:.1}, away from it {:.1}",
            bevel[0],
            bevel[1]
        );
        seen += 1;
    }
    assert!(seen >= 3, "{seen} lone note heads");
}

#[test]
fn notes_cast_their_shadows_away_from_the_key() {
    // paper 3 to 6 units past a note's edge: away from the key >= 8 levels darker
    let heads = lone_heads();
    let mut seen = 0;
    for (k, head) in heads.iter().take(6) {
        let pic = picture_in(*k, MOOD);
        let p = first_aim(&pic);
        let view = (head.x, head.y, 1.0);
        let img = pic.draw(p, view).0;
        let printed = pic.paper.view(view);
        let key = World::new(&Draw { pic: &pic, p, view }, None).key;
        let (kx, ky) = unit(key[0] - head.x, key[1] - head.y);
        // the head's outline: its points a quarter unit apart with a neighbour outside it
        let r = paper::reach(head);
        let n = (4.0 * r) as i32;
        let mut edge = Vec::new();
        for i in -n..=n {
            for j in -n..=n {
                let (x, y) = (head.x + f64::from(i) / 4.0, head.y + f64::from(j) / 4.0);
                let out = [(0.25, 0.0), (-0.25, 0.0), (0.0, 0.25), (0.0, -0.25)]
                    .iter()
                    .any(|(ox, oy)| !head.contains(x + ox, y + oy));
                if head.contains(x, y) && out {
                    edge.push((x, y));
                }
            }
        }
        let (mut toward, mut away) = (Vec::new(), Vec::new());
        let (cx, cy) = to_screen(view, head.x, head.y);
        let reach = r + 7.0;
        for sy in (cy - reach) as usize..=(cy + reach) as usize {
            for sx in (cx - reach) as usize..=(cx + reach) as usize {
                let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
                // bare paper as printed: no ink, staff line or clef
                if head.contains(x, y) || luma(printed.px(sx, sy)) < 215.0 {
                    continue;
                }
                let past = (edge.iter())
                    .map(|&(ex, ey)| ((x - ex) * (x - ex) + (y - ey) * (y - ey)).sqrt())
                    .fold(f64::INFINITY, f64::min);
                if !(3.0..=6.0).contains(&past) {
                    continue;
                }
                let (ux, uy) = unit(x - head.x, y - head.y);
                let along = ux * kx + uy * ky;
                if along > 0.5 {
                    toward.push(luma(img.px(sx, sy)));
                } else if along < -0.5 {
                    away.push(luma(img.px(sx, sy)));
                }
            }
        }
        assert!(
            toward.len() > 20 && away.len() > 20,
            "{} and {} pixels",
            toward.len(),
            away.len()
        );
        let (lit, shaded) = (mean(&toward), mean(&away));
        assert!(
            shaded <= lit - 8.0,
            "{}: round the head at ({:.1}, {:.1}): toward the key {lit:.1}, away from it {shaded:.1}",
            name(&MATCHES[*k]),
            head.x,
            head.y
        );
        seen += 1;
    }
    assert!(seen >= 3, "{seen} lone note heads");
}

#[test]
fn written_cover_rises_on_its_time() {
    // each Write's piece middle: height 0.0 an eighth before its time (where no cover stood near it then), >= 0.8 once
    // written
    let (mut rose, mut bare) = (0, 0);
    for m in MATCHES.iter() {
        let relief = Relief::new(m, &Bites::new(m));
        let eighth = m.clock.bar / 8.0;
        let writes: Vec<&bf_barfight::Write> = m.turns.iter().flat_map(|turn| &turn.writes).collect();
        for w in &writes {
            let (x, y) = middle(&w.piece);
            let rect = [x - 12.0, y - 12.0, x + 12.0, y + 12.0];
            let h = relief.at(w.t + eighth, rect).height(x, y);
            assert!(
                h >= 0.8,
                "{}: the piece written at {:.3} s stands {h:.3} once written",
                name(m),
                w.t
            );
            rose += 1;
            let before = w.t - eighth;
            let clear = m.cover.iter().all(|piece| clear_of(piece, x, y, 6.0))
                && (writes.iter())
                    .filter(|o| o.t <= before)
                    .all(|o| clear_of(&o.piece, x, y, 6.0))
                && clear_of_rests(m, before, x, y, 6.0);
            if clear {
                let h = relief.at(before, rect).height(x, y);
                assert!(
                    h == 0.0,
                    "{}: the piece written at {:.3} s stands {h} an eighth before",
                    name(m),
                    w.t
                );
                bare += 1;
            }
        }
    }
    // MATCHES write 19 pieces, 9 of them where nothing stood near an eighth before
    assert!(rose >= 15 && bare >= 6, "{rose} pieces written, {bare} on bare paper");
}

#[test]
fn frames_agree_on_any_thread() {
    // MATCHES[3] frames 0, 37, 900, 1500, nf - 1: one thread in order == four threads in reverse, byte for byte
    let pic = picture_in(3, MOOD);
    let frames = [0, 37, 900, 1500, pic.nf() - 1];
    let one: Vec<Rgb8> = frames.iter().map(|&f| pic.frame(f)).collect();
    let mut four: Vec<Option<Rgb8>> = vec![None; frames.len()];
    std::thread::scope(|s| {
        let handles: Vec<_> = (0..4)
            .map(|k| {
                let pic = &pic;
                // each thread its share, the last frames first
                let mine: Vec<usize> = (0..frames.len()).rev().filter(|i| i % 4 == k).collect();
                s.spawn(move || mine.into_iter().map(|i| (i, pic.frame(frames[i]))).collect::<Vec<_>>())
            })
            .collect();
        for h in handles {
            for (i, img) in h.join().expect("a frame") {
                four[i] = Some(img);
            }
        }
    });
    for (i, (a, b)) in one.iter().zip(&four).enumerate() {
        assert!(Some(a) == b.as_ref(), "frame {} differs on four threads", frames[i]);
    }
}

/// Whether a bite of a tear the page had torn by the picture's time `p`, of a turn after `turn` (any turn for printed
/// cover, `None`), reaches within 4 units of the page point (`x`, `y`).
fn bitten_since(bites: &Bites, turn: Option<usize>, p: f64, x: f64, y: f64) -> bool {
    (bites.tears_done(p))
        .filter(|tear| turn.is_none_or(|k| tear.turn > k))
        .any(|tear| tear.bites.iter().any(|b| b.edge(x, y) < 4.0))
}

#[test]
fn the_relief_reads_at_any_cover() {
    // matches played as `play` plays them, with BarSettings' balls 1 and 4 and cover 0.0 and 1.0: frames at the first
    // aim, a landing and the end draw; at cover 0.0 height is 0.0 everywhere off the cover (the engine prints two
    // pieces even at cover 0.0: the cover's count is round(2 + 15 cover)); at 1.0 every piece's middle stands >= 0.8
    // (each piece still standing: printed or written by then, no bite reaching its middle since)
    let (trumpet, tuba) = (kit("TRUMPET").expect("TRUMPET"), kit("TUBA").expect("TUBA"));
    let (mut off, mut stood) = (0, 0);
    for balls in [1, 4] {
        for cover in [0.0, 1.0] {
            let bar = BarSettings {
                balls,
                cover,
                ..BarSettings::DEFAULT
            };
            let m = play_with(trumpet, tuba, bar, 120.0, 7);
            let pic = picture_of(Arc::new(m.clone()), art(30));
            let landing = (m.turns.iter())
                .find(|turn: &&Turn| !turn.bites.is_empty())
                .map_or(m.clock.bar * 4.0, |turn| turn.bites[0].t);
            let end = picture_time(&m, (pic.nf() - 1) as f64 / f64::from(pic.fps()));
            for p in [first_aim(&pic), landing, end] {
                for view in [cam_at(pic.cam_keys(), p), WHOLE] {
                    let (img, _) = pic.draw(p, view);
                    assert_eq!((img.w, img.h), (W, H));
                }
                let f = pic.scene.relief.at(p, PAGE);
                let written: Vec<(usize, &bf_barfight::Write)> = (m.turns.iter().enumerate())
                    .flat_map(|(k, turn)| turn.writes.iter().map(move |w| (k, w)))
                    .filter(|(_, w)| w.t <= p)
                    .collect();
                if cover == 0.0 {
                    for i in 0..72 {
                        for j in 0..64 {
                            let (x, y) = (5.0 + 10.0 * f64::from(i), 5.0 + 10.0 * f64::from(j));
                            let clear = m.cover.iter().all(|piece| clear_of(piece, x, y, 6.0))
                                && written.iter().all(|(_, w)| clear_of(&w.piece, x, y, 6.0))
                                && clear_of_rests(&m, p, x, y, 6.0);
                            if clear {
                                let h = f.height(x, y);
                                assert!(h == 0.0, "{}: ({x}, {y}) at {p:.3} stands {h}", name(&m));
                                off += 1;
                            }
                        }
                    }
                } else {
                    let eighth = m.clock.bar / 8.0;
                    let pieces = (m.cover.iter().map(|piece| (None, piece))).chain(
                        (written.iter())
                            .filter(|(_, w)| w.t + eighth <= p)
                            .map(|(k, w)| (Some(*k), &w.piece)),
                    );
                    for (turn, piece) in pieces {
                        let (x, y) = middle(piece);
                        if bitten_since(&pic.scene.bites, turn, p, x, y) {
                            continue;
                        }
                        let h = f.height(x, y);
                        assert!(
                            h >= 0.8,
                            "{}: the piece at ({x:.1}, {y:.1}) at {p:.3} stands {h:.3}",
                            name(&m)
                        );
                        stood += 1;
                    }
                }
            }
        }
    }
    assert!(
        off > 5000 && stood > 40,
        "{off} points off the cover, {stood} pieces standing"
    );
}

#[test]
fn the_floor_keeps_wide_balls_readable() {
    assert_eq!((drawn_r(0.5), drawn_r(14.0 / 22.0), drawn_r(1.0)), (14.0, 14.0, 22.0));
    assert!((drawn_r(1.8) - 39.6).abs() < 1e-9);
    assert_eq!(BALL_R, 22.0);
    // MATCHES[0] as its balls land (every ball standing on the page): every ball is in Lit.balls where the camera puts
    // it, 14 px round at the whole page and 30.8 at z 1.4 with the camera on it; at the whole page it is drawn that big
    let pic = picture_in(0, MOOD);
    let (m, p) = (pic.record(), landed(&pic));
    let whole = pic.lit(p, None, WHOLE);
    assert_eq!(whole.balls.len(), m.balls.len(), "at the whole page: {:?}", whole.balls);
    for (i, b) in m.balls.iter().enumerate() {
        let close = (b.x, b.y, 1.4);
        for (view, lit, rp) in [(WHOLE, &whole, 14.0), (close, &pic.lit(p, None, close), 30.8)] {
            let shown = (lit.balls.iter())
                .find(|s| s.ball == i)
                .unwrap_or_else(|| panic!("ball {i} is not shown at {view:?}"));
            let (sx, sy) = to_screen(view, b.x, b.y);
            assert!(
                (shown.rp - rp).abs() < 1e-9
                    && (shown.s.0 - sx).abs() < 1e-9
                    && (shown.s.1 - sy).abs() < 1e-9
                    && !shown.on_card,
                "ball {i} at {view:?}: {shown:?}, not at ({sx:.1}, {sy:.1}) and {rp} round"
            );
            if view != WHOLE {
                continue;
            }
            // its pixels, a glass ball's with the test balls' gold square for its instrument: within 3 px of its middle
            // the instrument; from 0.45 rp to 2 px inside its edge glass tinted its side's colour (red over green and
            // blue, or blue over red and green); in the 1.5 px inside its edge its rim, a third of it at the least as
            // strongly coloured as the plain discs were
            let side = m.balls[i].side;
            let strong = |[r, g, b]: [i32; 3]| match side {
                Side::A => r >= g + 80 && r >= b + 80,
                Side::B => b >= r + 80 && b >= g + 50,
            };
            let tinted = |[r, g, b]: [i32; 3]| match side {
                Side::A => r >= g + 30 && r >= b + 30,
                Side::B => b >= r + 30 && b >= g + 20,
            };
            let gold = |[r, g, b]: [i32; 3]| r >= 120 && g >= 90 && b <= 70;
            // pixels, and of them those as wanted
            let (mut mid, mut glass, mut rim) = ([0_usize; 2], [0_usize; 2], [0_usize; 2]);
            for y in (sy - rp - 1.0) as usize..=(sy + rp + 1.0) as usize {
                for x in (sx - rp - 1.0) as usize..=(sx + rp + 1.0) as usize {
                    let (dx, dy) = (x as f64 + 0.5 - sx, y as f64 + 0.5 - sy);
                    let d = dmath::hypot(dx, dy);
                    let c = lit.img.px(x, y);
                    let c = [c[0], c[1], c[2]].map(i32::from);
                    let (count, as_wanted) = match d {
                        d if d <= 3.0 => (&mut mid, gold(c)),
                        d if d >= 0.45 * rp && d < rp - 2.0 => (&mut glass, tinted(c)),
                        d if d >= rp - 2.0 && d <= rp - 0.5 => (&mut rim, strong(c)),
                        _ => continue,
                    };
                    count[0] += 1;
                    count[1] += usize::from(as_wanted);
                }
            }
            let most = |[n, of]: [usize; 2]| n > 0 && of as f64 >= 0.85 * n as f64;
            assert!(
                most(mid) && most(glass) && rim[0] > 0 && 3 * rim[1] >= rim[0],
                "ball {i} at the whole page ({mid:?} of its middle its instrument's gold, {glass:?} of its glass \
                 tinted its side's colour, {rim:?} of its rim the side's)"
            );
        }
    }
}

/// The picture time the balls land on the page from the line-up card (bar 1's end, as the first turn starts to aim):
/// every ball standing, the page bare but for its printed cover.
fn landed(pic: &BarPicture) -> f64 {
    pic.screen.times.landed
}

/// The sample's first match on a bare page (its printed cover taken off: the paper with its staves and clefs, no ink),
/// lit by `mood`, its ball 0 moved to the page point `at`.
fn bare_page(mood: Mood, at: (f64, f64)) -> BarPicture {
    let mut m = MATCHES[0].clone();
    m.cover.clear();
    (m.balls[0].x, m.balls[0].y) = at;
    picture_of(Arc::new(m), BarArt { mood, ..art(30) })
}

#[test]
fn a_ball_casts_its_shadow_away_from_the_key() {
    // a ball on bare paper (between two staves) at z 1.0, mood A: in the ring from rp + 1 to 1.3 rp px round its
    // middle, the quarter away from the key (down and right) is >= 5 levels darker than the quarter toward it
    let (x, y) = (360.0, 150.0);
    assert!(!paper::near_a_line(x, y, 1.3 * drawn_r(1.0) + 2.0));
    let pic = bare_page(MOOD_A, (x, y));
    let (p, view) = (landed(&pic), (x, y, 1.0));
    let img = pic.draw(p, view).0;
    let key = World::new(&Draw { pic: &pic, p, view }, None).key;
    let (ax, ay) = unit(x - key[0], y - key[1]);
    assert!(
        ax > 0.0 && ay > 0.0,
        "the key at {key:?} is not up and left of the ball"
    );
    let rp = drawn_r(view.2);
    let (cx, cy) = to_screen(view, x, y);
    let (mut away, mut toward) = (Vec::new(), Vec::new());
    let reach = 1.3 * rp + 1.0;
    for sy in (cy - reach) as usize..=(cy + reach) as usize {
        for sx in (cx - reach) as usize..=(cx + reach) as usize {
            let (dx, dy) = (sx as f64 + 0.5 - cx, sy as f64 + 0.5 - cy);
            let d = (dx * dx + dy * dy).sqrt();
            if !(rp + 1.0..=1.3 * rp).contains(&d) {
                continue;
            }
            let along = (dx * ax + dy * ay) / d;
            if along >= std::f64::consts::FRAC_1_SQRT_2 {
                away.push(luma(img.px(sx, sy)));
            } else if along <= -std::f64::consts::FRAC_1_SQRT_2 {
                toward.push(luma(img.px(sx, sy)));
            }
        }
    }
    assert!(
        away.len() > 100 && toward.len() > 100,
        "{} and {} pixels",
        away.len(),
        toward.len()
    );
    let (shaded, lit) = (mean(&away), mean(&toward));
    assert!(
        shaded <= lit - 5.0,
        "round the ball: {shaded:.1} on its quarter away from the key, {lit:.1} on its quarter toward it"
    );
}

/// A screen pixel round a ball: its offset from the ball's middle (px), and how much darker the ball makes it (levels
/// of luma).
type Shaded = ((f64, f64), f64);

/// What a ball standing on bare paper ([`bare_page`]) at the page point `at` takes off the lit page in `mood`, seen
/// through a view on it at the zoom `z`, the key moved right over it if `under`: each screen pixel within 2.5 drawn
/// radii of its middle, as its offset from the middle (px) and how much darker the backdrop is there with the ball than
/// with no ball (levels of luma); and the direction away from the key on the screen (none under it).
fn ball_shade(mood: Mood, at: (f64, f64), z: f64, under: bool) -> (Vec<Shaded>, (f64, f64)) {
    let pic = bare_page(mood, at);
    let (p, view) = (landed(&pic), (at.0, at.1, z));
    let d = Draw { pic: &pic, p, view };
    let backdrop = |ball: bool| {
        let mut w = World::new(&d, None);
        if under {
            w.key = [at.0, at.1, w.key[2]];
        }
        w.balls.retain(|b| ball && b.ball == 0);
        let mut arr: Img<f32> = Img::new(W, H, 3);
        w.backdrop(&mut arr);
        (arr, w.key)
    };
    let ((with, key), (without, _)) = (backdrop(true), backdrop(false));
    let luma32 = |a: &Img<f32>, sx: usize, sy: usize| {
        let c = a.px(sx, sy);
        0.299 * f64::from(c[0]) + 0.587 * f64::from(c[1]) + 0.114 * f64::from(c[2])
    };
    let (rp, (cx, cy)) = (drawn_r(z), to_screen(view, at.0, at.1));
    let reach = 2.5 * rp;
    let mut px = Vec::new();
    for sy in (cy - reach).max(0.0) as usize..((cy + reach).ceil() as usize).min(H) {
        for sx in (cx - reach).max(0.0) as usize..((cx + reach).ceil() as usize).min(W) {
            let (dx, dy) = (sx as f64 + 0.5 - cx, sy as f64 + 0.5 - cy);
            if dx * dx + dy * dy <= reach * reach {
                px.push(((dx, dy), luma32(&without, sx, sy) - luma32(&with, sx, sy)));
            }
        }
    }
    let away = if under {
        (0.0, 0.0)
    } else {
        unit(at.0 - key[0], at.1 - key[1])
    };
    (px, away)
}

/// The darkness-weighted centre of `px` (each pixel's offset and darkness, as [`ball_shade`] gives them) over the
/// pixels whose offset's length `keep` keeps.
fn darkness_centre(px: &[Shaded], keep: impl Fn(f64) -> bool) -> (f64, f64) {
    let (mut sum, mut at) = (0.0, (0.0, 0.0));
    for &((dx, dy), dark) in px.iter().filter(|((dx, dy), _)| keep((dx * dx + dy * dy).sqrt())) {
        sum += dark;
        at = (at.0 + dark * dx, at.1 + dark * dy);
    }
    assert!(sum > 0.0, "no shadow");
    (at.0 / sum, at.1 / sum)
}

#[test]
fn the_shadow_stays_close_under_the_ball() {
    // the owner's 17:36Z note: in both moods, for a ball on bare paper at each page corner (60 units in), the page's
    // middle and the page's middle with the key right over it, at z 0.5, 1.0 and 1.8, the ball's shade (paper with the
    // ball minus paper without it):
    // - all of it (the backdrop draws no ball over it): its darkness-weighted centre lies within 0.3 drawn radii of
    //   the ball's middle, on the side away from the key;
    // - what shows round the drawn ball: its darkness-weighted centre is on the side away from the key, and >= 85% of
    //   its darkness lies within half a drawn radius of the ball's edge (the spike's shadows, a radius off, keep 45 to
    //   80% there where the key is far)
    // (What shows round the ball is the far side of the shadow only, so its own centre lies 0.45 to 0.75 drawn radii
    // out for a shadow centred 0.3 radii off: within 0.3 it would hold only for a shadow about 0.08 radii off.)
    let spots = [
        (60.0, 60.0),
        (PAGE_W - 60.0, 60.0),
        (60.0, PAGE_H - 60.0),
        (PAGE_W - 60.0, PAGE_H - 60.0),
        (PAGE_W / 2.0, PAGE_H / 2.0),
    ];
    let mut wrong = Vec::new();
    let mut cases = 0;
    for mood in [MOOD_A, MOOD_B] {
        for (at, under) in spots
            .iter()
            .map(|&at| (at, false))
            .chain([((PAGE_W / 2.0, PAGE_H / 2.0), true)])
        {
            for z in [0.5, 1.0, 1.8] {
                let (px, (ax, ay)) = ball_shade(mood, at, z, under);
                let rp = drawn_r(z);
                let along = |(cx, cy): (f64, f64)| (cx * ax + cy * ay) / rp;
                let all = darkness_centre(&px, |_| true);
                let shows = darkness_centre(&px, |d| d > rp);
                let dark = |keep: &dyn Fn(f64) -> bool| -> f64 {
                    (px.iter())
                        .filter(|((dx, dy), _)| keep((dx * dx + dy * dy).sqrt()))
                        .map(|&(_, dark)| dark)
                        .sum()
                };
                let near = dark(&|d| d > rp && d <= 1.5 * rp) / dark(&|d| d > rp);
                let off = (all.0 * all.0 + all.1 * all.1).sqrt() / rp;
                let away = under || (along(all) > 0.0 && along(shows) > 0.0);
                if off > 0.3 || !away || near < 0.85 {
                    wrong.push(format!(
                        "{} {at:?}{} z {z}: its centre {off:.3} radii off ({:.3} away), what shows {:.3} away, {:.0}% \
                         of it near the ball",
                        mood.tag,
                        if under { " under the key" } else { "" },
                        along(all),
                        along(shows),
                        100.0 * near
                    ));
                }
                cases += 1;
            }
        }
    }
    assert!(
        cases == 36 && wrong.is_empty(),
        "{} of {cases}: {}",
        wrong.len(),
        wrong.join("; ")
    );
}

#[test]
fn numbers_stand_on_the_drawn_ball() {
    // hud::number_foot at z 0.5 and 1.4 is 4 px above the drawn ball: by - drawn_r(z) - 4
    for z in [0.5, 1.4] {
        for (x, y) in [(120.0, 330.0), (600.0, 300.0), (360.0, 90.0)] {
            let view = (330.0, 300.0, z);
            let (bx, by) = to_screen(view, x, y);
            let (fx, fy) = number_foot(view, x, y);
            assert!(
                (fx - bx).abs() < 1e-9 && (fy - (by - drawn_r(z) - 4.0)).abs() < 1e-9,
                "the ball at ({x}, {y}) through {view:?}: its number's foot at ({fx:.2}, {fy:.2}), the ball's top at \
                 ({bx:.2}, {:.2})",
                by - drawn_r(z)
            );
        }
    }
}

#[test]
fn the_kit_sees_the_page_as_the_follow_cam_does() {
    // at z 0.5, 0.87, 1.4 and 1.8 round the centres (360, 320), (120, 500) and (615, 178), for page points across the
    // screen (under every 30th pixel across and 40th down, the edges included), the kit's view puts a point on the
    // paper within 1e-6 px of the follow cam (camera::to_screen) at z screen pixels a page unit (within 1e-9), and a
    // ball's middle, HB over the paper, within 1.5 px of it
    let pic = picture_in(0, MOOD);
    let mut seen = 0;
    for z in [0.5, 0.87, 1.4, 1.8] {
        for (cx, cy) in [(360.0, 320.0), (120.0, 500.0), (615.0, 178.0)] {
            let view = (cx, cy, z);
            let kit = pic.kit_view(view);
            for sy in (0..=H).step_by(40) {
                for sx in (0..=W).step_by(30) {
                    let (x, y) = to_page(view, sx as f64, sy as f64);
                    let (fx, fy) = to_screen(view, x, y);
                    let (kx, ky) = kit.to_screen(x, y, 0.0);
                    assert!(
                        (kx - fx).abs() <= 1e-6 && (ky - fy).abs() <= 1e-6,
                        "{view:?}: the page point ({x:.2}, {y:.2}) is at ({kx}, {ky}) in the kit's view, ({fx}, {fy}) \
                         in the follow cam's"
                    );
                    let ppu = kit.px_per_unit(x, y, 0.0);
                    assert!((ppu - z).abs() <= 1e-9, "{view:?} at ({x:.2}, {y:.2}): {ppu} px a unit");
                    let (hx, hy) = kit.to_screen(x, y, HB);
                    assert!(
                        dmath::hypot(hx - fx, hy - fy) <= 1.5,
                        "{view:?}: a ball's middle over ({x:.2}, {y:.2}) is at ({hx:.2}, {hy:.2}), not \
                         ({fx:.2}, {fy:.2})"
                    );
                    seen += 1;
                }
            }
        }
    }
    assert_eq!(seen, 4 * 3 * 17 * 13);
}

#[test]
fn kit_balls_sit_where_the_page_puts_them() {
    // MATCHES[0] at the whole page (as the balls land), at its first landing and at the K.O. close-up: every ball
    // standing on the page (balls::on_page) whose middle the camera shows is in Lit.balls, its middle within 1.5 px of
    // where the follow cam puts it and its radius within 0.5 px of drawn_r(z); every ball Lit.balls shows stands on the
    // page, and no popped ball is in it
    let pic = picture_in(0, MOOD);
    let m = pic.record();
    let landing = (m.turns.iter())
        .find(|turn| !turn.hits.is_empty())
        .expect("a turn that hit")
        .t_one;
    let close = (pic.cam_keys().iter())
        .find(|k| k.z == Z_KO)
        .expect("the K.O. close-up")
        .t;
    let (mut seen, mut popped) = (0, 0);
    for (what, t, view) in [
        ("the whole page", landed(&pic), Some(WHOLE)),
        ("the first landing", landing, None),
        ("the K.O. close-up", close, None),
    ] {
        let (p, view) = (picture_time(m, t), view.unwrap_or_else(|| pic.camera(t)));
        let lit = pic.lit(p, None, view);
        let standing = balls::on_page(&Draw { pic: &pic, p, view });
        for b in &standing {
            let (sx, sy) = to_screen(view, b.at.0, b.at.1);
            if !((0.0..W as f64).contains(&sx) && (0.0..H as f64).contains(&sy)) {
                continue;
            }
            let shown = (lit.balls.iter())
                .find(|s| s.ball == b.ball)
                .unwrap_or_else(|| panic!("{what}: ball {} at ({sx:.1}, {sy:.1}) is not shown", b.ball));
            assert!(
                !shown.on_card
                    && dmath::hypot(shown.s.0 - sx, shown.s.1 - sy) <= 1.5
                    && (shown.rp - drawn_r(view.2)).abs() <= 0.5,
                "{what}: ball {} is drawn as {shown:?}, not at ({sx:.2}, {sy:.2}) and {} round",
                b.ball,
                drawn_r(view.2)
            );
            seen += 1;
        }
        for shown in &lit.balls {
            assert!(
                standing.iter().any(|b| b.ball == shown.ball),
                "{what}: {shown:?} is shown but does not stand on the page"
            );
        }
        for i in (0..m.balls.len()).filter(|&i| pic.scene.lives.popped(i).is_some_and(|t| t <= p)) {
            assert!(
                lit.balls.iter().all(|s| s.ball != i),
                "{what}: ball {i} popped, but it is shown"
            );
            popped += 1;
        }
    }
    assert!(
        seen >= 2 * m.balls.len() && popped > 0,
        "{seen} balls seen, {popped} popped"
    );
}

// The shots in light (Task V5).

/// TRUMPET (three eighth notes on a line) against TUBA (a bell with ripples), two a side at 118 bpm: the sample fight's
/// pair.
fn trumpet_tuba() -> Arc<Match> {
    let bar = BarSettings {
        balls: 2,
        ..BarSettings::DEFAULT
    };
    Arc::new(play_with(
        kit("TRUMPET").expect("TRUMPET"),
        kit("TUBA").expect("TUBA"),
        bar,
        118.0,
        5,
    ))
}

/// The first plain shot `side` fires in `m` whose way runs 80 units or more, in flight: its turn, the picture time
/// 0.55 of the way from its launch to its first contact, its head then (a page point) and the way it flies there (a
/// unit vector on the page).
fn mid_flight(m: &Match, side: Side) -> (usize, f64, (f64, f64), (f64, f64)) {
    let (bar, eighth) = (m.clock.bar, m.clock.bar / 8.0);
    (m.turns.iter().enumerate())
        .filter(|(_, turn)| turn.side == side && turn.play == Play::Shot)
        .find_map(|(k, turn)| {
            let tr = turn.traces.first().filter(|tr| tr.path.pts.len() > 40)?;
            let first = (tr.contacts.first()).map_or(turn.t_one, |&(_, slot)| turn.t_one + f64::from(slot) * eighth);
            let launch = first - flight::beats(tr.flight) * bar / 4.0;
            let p = launch + 0.55 * (first - launch);
            let head = shot_pos(tr, turn.t_one, bar, p)?;
            let back = shot_pos(tr, turn.t_one, bar, p - 0.02)?;
            let (dx, dy) = (head[0] - back[0], head[1] - back[1]);
            let l = dmath::hypot(dx, dy);
            (l > 0.0).then_some((k, p, (head[0], head[1]), (dx / l, dy / l)))
        })
        .expect("a shot in flight")
}

/// The light turn `k`'s shots and hits add at the picture time `p` through `view`, on black.
fn shot_light(pic: &BarPicture, k: usize, p: f64, view: (f64, f64, f64)) -> Img<f32> {
    let mut arr: Img<f32> = Img::new(W, H, 3);
    fly(&mut arr, &Draw { pic, p, view }, k);
    arr
}

/// The luma of the pixel (`x`, `y`) of `a`.
fn luma_f(a: &Img<f32>, x: usize, y: usize) -> f64 {
    let c = a.px(x, y);
    0.299 * f64::from(c[0]) + 0.587 * f64::from(c[1]) + 0.114 * f64::from(c[2])
}

/// Which pixels round the head on the screen point `c` the shot's `light` lights (a channel over 40), in the head's
/// own frame: from 40 pixels behind it to 16 ahead along the way it flies (`dir`), 20 to each side.
fn head_mask(light: &Img<f32>, c: (f64, f64), dir: (f64, f64)) -> Vec<bool> {
    let mut out = Vec::new();
    for a in -40..=16 {
        for b in -20..=20 {
            let (a, b) = (f64::from(a), f64::from(b));
            let (x, y) = (c.0 + a * dir.0 - b * dir.1, c.1 + a * dir.1 + b * dir.0);
            let on = (0.0..W as f64).contains(&x) && (0.0..H as f64).contains(&y);
            out.push(on && light.px(x as usize, y as usize).iter().any(|&v| v > 40.0));
        }
    }
    out
}

/// The brightest luma of `img` within `r` pixels of the screen point `c`.
fn brightest(img: &Rgb8, c: (f64, f64), r: f64) -> f64 {
    let mut top = 0.0_f64;
    for y in (c.1 - r).floor().max(0.0) as usize..((c.1 + r).ceil() as usize).min(H) {
        for x in (c.0 - r).floor().max(0.0) as usize..((c.0 + r).ceil() as usize).min(W) {
            if dmath::hypot(x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1) <= r {
                top = top.max(luma(img.px(x, y)));
            }
        }
    }
    top
}

#[test]
fn each_fighter_shoots_its_own_shape() {
    // TRUMPET (Eighth, Line, 3) and TUBA (Bell, Ripples) mid-flight at z 1.0: lit masks round the heads differ
    // (IoU < 0.8); each head's brightest pixel >= 235 luma; in both moods
    let m = trumpet_tuba();
    let mid = (W as f64 / 2.0, H as f64 / 2.0);
    for mood in [MOOD_A, MOOD_B] {
        let pic = picture_of(m.clone(), BarArt { mood, ..art(30) });
        let masks: Vec<Vec<bool>> = [Side::A, Side::B]
            .into_iter()
            .map(|side| {
                let (k, p, head, dir) = mid_flight(&m, side);
                let view = (head.0, head.1, 1.0);
                let size = shot_look(&m.names[side.index()]).size;
                let top = brightest(&pic.draw(p, view).0, mid, size);
                assert!(
                    top >= 235.0,
                    "{} {side:?}: the head's brightest luma {top:.1}",
                    mood.tag
                );
                let mask = head_mask(&shot_light(&pic, k, p, view), mid, dir);
                let lit = mask.iter().filter(|&&on| on).count();
                assert!(lit > 150, "{} {side:?}: {lit} pixels lit round the head", mood.tag);
                mask
            })
            .collect();
        let both = masks[0].iter().zip(&masks[1]).filter(|&(a, b)| *a && *b).count();
        let either = masks[0].iter().zip(&masks[1]).filter(|&(a, b)| *a || *b).count();
        assert!(
            (both as f64) < 0.8 * either as f64,
            "{}: TRUMPET's and TUBA's heads light {both} of the same {either} pixels",
            mood.tag
        );
    }
}

#[test]
fn a_dark_side_still_shoots_light() {
    // side colours [24, 20, 30] and [250, 246, 236] mid-flight, a pixel a unit round the head: the core >= 235 luma;
    // the halo 2 to 4 px off it (where it lies on paper) differs from the paper beside it by >= 25 levels
    let m = trumpet_tuba();
    let art = BarArt {
        colors: [[24, 20, 30], [250, 246, 236]],
        ..art(30)
    };
    let pic = picture_of(m.clone(), art);
    for side in [Side::A, Side::B] {
        let (core, halo, beside) = shot_against_paper(&pic, &m, side);
        assert!(core.len() >= 10, "{side:?}: {} pixels of core", core.len());
        assert!(mean(&core) >= 235.0, "{side:?}: the core's luma {:.1}", mean(&core));
        assert!(
            halo.len() >= 20 && beside.len() >= 40,
            "{side:?}: {} halo pixels, {} beside",
            halo.len(),
            beside.len()
        );
        let (halo, beside) = (mean(&halo), mean(&beside));
        assert!(
            (halo - beside).abs() >= 25.0,
            "{side:?}: the halo's luma {halo:.1}, the paper beside it {beside:.1}"
        );
    }
}

/// A shot of `side`'s light against the paper it flies over, mid-flight ([`mid_flight`]), in the picture through a
/// view a pixel a unit centred on its head, as lumas: its core (the pixels within 30 px of the head its light alone
/// lights white-hot, luma >= 235); its halo (the paper within 36 px of the head 2 to 4 px off the core); and the paper
/// beside the head, 16 to 30 px to either side of its way and at most 12 px along it, where its light alone does not
/// reach.
fn shot_against_paper(pic: &BarPicture, m: &Match, side: Side) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let (k, p, head, dir) = mid_flight(m, side);
    let view = (head.0, head.1, 1.0);
    let light = shot_light(pic, k, p, view);
    let (img, _) = pic.draw(p, view);
    let printed = pic.paper.view(view);
    let c = to_screen(view, head.0, head.1);
    let from_head = |x: usize, y: usize| dmath::hypot(x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
    let near: Vec<(usize, usize)> = (0..H)
        .flat_map(|y| (0..W).map(move |x| (x, y)))
        .filter(|&(x, y)| from_head(x, y) <= 36.0)
        .collect();
    let paper = |x: usize, y: usize| luma(printed.px(x, y)) >= 215.0;
    let core: Vec<(usize, usize)> = (near.iter().copied())
        .filter(|&(x, y)| from_head(x, y) <= 30.0 && luma_f(&light, x, y) >= 235.0)
        .collect();
    let off = |x: usize, y: usize| {
        (core.iter())
            .map(|&(cx, cy)| dmath::hypot(x as f64 - cx as f64, y as f64 - cy as f64))
            .fold(f64::INFINITY, f64::min)
    };
    let halo = (near.iter().copied()).filter(|&(x, y)| (2.0..=4.0).contains(&off(x, y)) && paper(x, y));
    let beside = (near.iter().copied()).filter(|&(x, y)| {
        let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
        let (along, across) = (dx * dir.0 + dy * dir.1, (dy * dir.0 - dx * dir.1).abs());
        let dark = light.px(x, y).iter().all(|&v| v < 2.0);
        along.abs() <= 12.0 && (16.0..=30.0).contains(&across) && dark && paper(x, y)
    });
    let lumas = |px: &mut dyn Iterator<Item = (usize, usize)>| px.map(|(x, y)| luma(img.px(x, y))).collect::<Vec<_>>();
    (
        lumas(&mut core.iter().copied()),
        lumas(&mut halo.into_iter()),
        lumas(&mut beside.into_iter()),
    )
}

#[test]
fn the_head_lights_the_page() {
    // mood B, in World::backdrop's output: paper within 20 units of a head is >= 10 levels brighter than with the
    // emitters cleared
    let m = trumpet_tuba();
    let pic = picture_of(
        m.clone(),
        BarArt {
            mood: MOOD_B,
            ..art(30)
        },
    );
    let (_, p, head, _) = mid_flight(&m, Side::A);
    let view = (head.0, head.1, 1.0);
    let d = Draw { pic: &pic, p, view };
    let mut w = World::new(&d, None);
    assert!(
        (w.heads.iter()).any(|e| dmath::hypot(e.at[0] - head.0, e.at[1] - head.1) < 1e-6 && e.at[2] == HB),
        "no light at the head: {:?}",
        w.heads
    );
    let mut lit: Img<f32> = Img::new(W, H, 3);
    w.backdrop(&mut lit);
    w.emitters.clear();
    w.heads.clear();
    let mut dark: Img<f32> = Img::new(W, H, 3);
    w.backdrop(&mut dark);
    let printed = pic.paper.view(view);
    let mut n = 0;
    for sy in 290..350 {
        for sx in 150..210 {
            let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
            if dmath::hypot(x - head.0, y - head.1) <= 20.0 && luma(printed.px(sx, sy)) >= 215.0 {
                let rise = luma_f(&lit, sx, sy) - luma_f(&dark, sx, sy);
                assert!(rise >= 10.0, "({x:.1}, {y:.1}) rises by {rise:.1}");
                n += 1;
            }
        }
    }
    assert!(n > 300, "{n} pixels of paper within 20 units of the head");
}

#[test]
fn a_head_never_burns_the_paper() {
    // in each mood, in World::backdrop's output, a head's light far stronger than any the frame files, over a head
    // mid-flight: no paper on the page ends brighter than BURN (a dither step over it) where it was not already, while
    // paper in the dark (luma under 120) is lifted by 40 levels at the least somewhere
    let m = trumpet_tuba();
    let (_, p, head, _) = mid_flight(&m, Side::A);
    let view = (head.0, head.1, 1.0);
    for mood in [MOOD_A, MOOD_B] {
        let pic = picture_of(m.clone(), BarArt { mood, ..art(30) });
        let d = Draw { pic: &pic, p, view };
        let mut w = World::new(&d, None);
        w.heads.clear();
        let mut dark: Img<f32> = Img::new(W, H, 3);
        w.backdrop(&mut dark);
        w.heads.push(Emitter {
            at: [head.0, head.1, HB],
            rgb: [4.0; 3],
            r: 400.0,
        });
        let mut lit: Img<f32> = Img::new(W, H, 3);
        w.backdrop(&mut lit);
        let printed = pic.paper.view(view);
        let (mut paper, mut lifted) = (0, 0.0_f64);
        for sy in 0..H {
            for sx in 0..W {
                let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
                if !((0.0..PAGE_W).contains(&x) && (0.0..PAGE_H).contains(&y)) || luma(printed.px(sx, sy)) < 215.0 {
                    continue;
                }
                let (before, after) = (luma_f(&dark, sx, sy), luma_f(&lit, sx, sy));
                assert!(
                    after <= before.max(BURN) + 5.0,
                    "{} ({x:.1}, {y:.1}): {before:.1} lit to {after:.1}",
                    mood.tag
                );
                paper += 1;
                if before < 120.0 {
                    lifted = lifted.max(after - before);
                }
            }
        }
        assert!(paper > 20_000, "{}: {paper} pixels of paper", mood.tag);
        if mood.tag == "B" {
            assert!(
                lifted >= 40.0,
                "B: the paper in the dark lifted by {lifted:.1} at the most"
            );
        }
    }
}

#[test]
fn a_hit_sparks_for_six_tenths() {
    // shots::sparks on black: light at age 0.3 s, none at 0.6 s or later; a frame at 30 fps and one at 60 fps at
    // the same time agree on them
    let sparked = |age: f64| {
        let mut arr: Img<f32> = Img::new(W, H, 3);
        sparks(&mut arr, (180.0, 320.0), age, [230.0, 60.0, 60.0], 11, drawn_r(1.0));
        let lit = arr.data.chunks(3).filter(|c| c.iter().any(|&v| v > 40.0)).count();
        (lit, arr.data.iter().map(|&v| f64::from(v)).sum::<f64>())
    };
    for age in [0.0, 0.1, 0.3, 0.45] {
        assert!(sparked(age).0 >= 20, "at {age} s: {} pixels lit", sparked(age).0);
    }
    for age in [-0.01, 0.6, 0.61, 0.75, 1.0, 5.0] {
        assert_eq!(sparked(age).1, 0.0, "at {age} s");
    }
    // a hit in the match, and the first 30 fps frame 0.25 s into it: the 30 fps and the 60 fps pictures draw the
    // same sparks then
    let m = trumpet_tuba();
    let (k, hit) = (m.turns.iter().enumerate())
        .find_map(|(k, turn)| turn.hits.first().map(|h| (k, h)))
        .expect("a hit");
    let f = (0..1830)
        .find(|&f| picture_time(&m, f64::from(f) / 30.0) >= hit.t + 0.25)
        .expect("a frame after the hit");
    let t = f64::from(f) / 30.0;
    let p = picture_time(&m, t);
    assert!(p < hit.t + 0.5, "{p} is {} s into the hit", p - hit.t);
    let (at30, at60) = (picture_of(m.clone(), art(30)), picture_of(m.clone(), art(60)));
    let view = at30.camera(t);
    assert_eq!(view, at60.camera(t));
    let (a, b) = (shot_light(&at30, k, p, view), shot_light(&at60, k, p, view));
    assert!(a.data == b.data, "the 30 and the 60 fps pictures disagree at {t} s");
    let c = to_screen(view, hit.x, hit.y);
    let round = (0..H)
        .flat_map(|y| (0..W).map(move |x| (x, y)))
        .filter(|&(x, y)| dmath::hypot(x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1) <= 120.0)
        .filter(|&(x, y)| a.px(x, y).iter().any(|&v| v > 40.0))
        .count();
    assert!(round >= 20, "{round} pixels lit round the hit at {t} s");
}

#[test]
fn glow_k_scales_each_light_once() {
    // carried V1 minor m2: one place (World::new) applies the mood's glow_k, to every emitter, every head's light and
    // every glow the page files. Mid-flight of a shot, a picture whose glow_k is 2.5 has each emitter (the shooter's)
    // and each head's light 2.5 times the light of one whose glow_k is 1, and each glow (the head's, the trail's, the
    // aim ring's) 2.5 times as strong; the kit's glows hook files the world's glows as they are (world.rs)
    let m = trumpet_tuba();
    let (_, p, head, _) = mid_flight(&m, Side::A);
    let view = (head.0, head.1, 1.0);
    let lights = |glow_k: f64| {
        let pic = picture_of(
            m.clone(),
            BarArt {
                mood: Mood { glow_k, ..MOOD_A },
                ..art(30)
            },
        );
        let d = Draw { pic: &pic, p, view };
        let w = World::new(&d, None);
        let mut glows = Vec::new();
        w.glows(&mut glows);
        (w.emitters.iter().chain(&w.heads).copied().collect::<Vec<_>>(), glows)
    };
    let ((e1, g1), (e2, g2)) = (lights(1.0), lights(2.5));
    let at_head = |e: &Emitter| dmath::hypot(e.at[0] - head.0, e.at[1] - head.1) < 1e-6;
    assert!(e1.iter().any(at_head), "no light at the head: {e1:?}");
    assert!(e1.iter().any(|e| e.r == 50.0), "no shooter's emitter: {e1:?}");
    let mid = (W as f64 / 2.0, H as f64 / 2.0);
    assert!(
        (g1.iter()).any(|g| dmath::hypot(g.x - mid.0, g.y - mid.1) < 1e-6),
        "no glow at the head: {g1:?}"
    );
    assert_eq!(e1.len(), e2.len());
    for (a, b) in e1.iter().zip(&e2) {
        assert!(a.at == b.at && a.r == b.r, "{a:?} and {b:?}");
        for (x, y) in a.rgb.iter().zip(b.rgb) {
            assert!((y - 2.5 * x).abs() <= 1e-12, "{a:?} and {b:?}");
        }
    }
    assert_eq!(g1.len(), g2.len());
    for (a, b) in g1.iter().zip(&g2) {
        assert!(
            a.x == b.x && a.y == b.y && a.r == b.r && a.col == b.col && (b.inten - 2.5 * a.inten).abs() <= 1e-12,
            "{a:?} and {b:?}"
        );
    }
}
