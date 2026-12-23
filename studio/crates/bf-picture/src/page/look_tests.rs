//! The new look's tests (the Bar Fight look plan): the page lit by its mood as look spike 2 measured it, the pool
//! following the camera, the mood's vignette, the frame's emitters lighting the page, a fresh bite's ember, the
//! cover standing in relief (its bevel lit from the key, its shadows cast away from it, written cover rising on its
//! time, at any cover, the same on any thread), the floating balls (drawn no smaller than the floor, their shadows
//! cast away from the key and held close under them, the numbers standing on them, the kit's glass wearing the turn and
//! the states), the shots in light (each fighter's own shape, at the wide zooms too, a dark or a pale side's too, the
//! heads lighting the page, the hits' sparks, the mood's glow_k applied once), and the specials in light (each one's
//! sight, a lights-out dimming the page and the shooter's glow, a shield's glass dome, what a shield and a cover bring
//! their own side shown while the follow cam is there, MIC DROP's microphone), and the popped balls' glass (one shatter
//! a pop, breaking where the ball stood and lying still to the end, under the cards) and the K.O.'s light, which is no
//! flash. They pin relations between regions and colour families, never one PC's pixels.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use bf_barfight::kit::{Form, KITS, Trick, kit};
use bf_barfight::page::{BALL_R, CoverPiece, PAGE_H, PAGE_W, PieceKind};
use bf_barfight::time::Clock;
use bf_barfight::world::StatusKind;
use bf_barfight::{Match, Play, Side, Status, Turn, flight};
use bf_core::dmath;
use bf_core::fightfile::BarSettings;

use super::balls::{self, FROST, GLOW, SINK, drawn_r};
use super::bites::{Bites, EMBER_S, ember};
use super::camera::{CamKey, WHOLE, Z_KO, framed_plan, to_page, to_screen};
use super::hud::number_foot;
use super::lit::{BURN, Emitter, HB, World, lifted};
use super::looks::{Pose, light_posed};
use super::relief::Relief;
use super::shatter::{self, shatters};
use super::shots::{self, HEAD_Z, fly, form_of, head_px, sparks, trick_of};
use super::specials::{self, Fall, sights};
use super::strike::Struck;
use super::tests::{MATCHES, TEMPOS, art, luma, name, on_every_core, picture_of, play, play_with, printed, turn_shots};
use super::{
    BarArt, BarPicture, Draw, Glyph, MOOD, MOOD_A, MOOD_B, Mood, ShotLook, cam_at, paper, picture_time, shot_look,
    shot_pos,
};
use crate::boxlook::{Ball, BallArt};
use crate::config::{H, W};
use crate::img::{Img, Rgb8};
use crate::look::DefaultLook;
use crate::sprite::{Face, Mesh};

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
    let printed = printed(&pic).view(view);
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
    let page = printed(&pic);
    let (x, y, view) = (0..27)
        .flat_map(|i| (0..30).map(move |j| (60.0 + 22.0 * f64::from(i), 20.0 + 10.0 * f64::from(j))))
        .find_map(|(x, y)| {
            let view = (x, y + 150.0, 1.0);
            let printed = page.view(view);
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
        let printed = printed(&pic).view(view);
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
    // MATCHES[0] at the whole page (as the balls land), at its first landing and at the K.O. close-up, and the sample's
    // first weakened ball at z 1.8 on it while it is sunk: every ball standing on the page (balls::on_page) whose
    // middle the camera shows is in Lit.balls, its middle within 1.5 px of where the follow cam puts it and its radius
    // within 0.5 px of drawn_r(z) shrunk by 0.35 of its sink (balls::glass's, the kit's shrink: a weakened ball is
    // drawn smaller, under the floor even, ruling R76); every ball Lit.balls shows stands on the page, and no popped
    // ball is in it; the weakened ball is sunk all the way (SINK)
    let first = picture_in(0, MOOD);
    let m = first.record();
    let landing = (m.turns.iter())
        .find(|turn| !turn.hits.is_empty())
        .expect("a turn that hit")
        .t_one;
    let close = (first.cam_keys().iter())
        .find(|k| k.z == Z_KO)
        .expect("the K.O. close-up")
        .t;
    let (j, weak, t0, _) = first_state(StatusKind::Weakened, StatusKind::Recovered, false);
    let sunk = picture_in(j, MOOD);
    let at = sunk.record().balls[weak].clone();
    let (mut seen, mut popped, mut sinks) = (0, 0, Vec::new());
    for (pic, what, t, view) in [
        (&first, "the whole page", landed(&first), Some(WHOLE)),
        (&first, "the first landing", landing, None),
        (&first, "the K.O. close-up", close, None),
        (
            &sunk,
            "a weakened ball",
            t0 + 1.5 * sunk.record().clock.bar / 8.0,
            Some((at.x, at.y, 1.8)),
        ),
    ] {
        let m = pic.record();
        let (p, view) = (picture_time(m, t), view.unwrap_or_else(|| pic.camera(t)));
        let lit = pic.lit(p, None, view);
        let d = Draw { pic, p, view };
        let w = World::new(&d, None);
        let glass = balls::glass(&w, &w.balls, &pic.kit_view(view));
        for (b, g) in w.balls.iter().zip(&glass) {
            let (sx, sy) = to_screen(view, b.at.0, b.at.1);
            if !((0.0..W as f64).contains(&sx) && (0.0..H as f64).contains(&sy)) {
                continue;
            }
            let shown = (lit.balls.iter())
                .find(|s| s.ball == b.ball)
                .unwrap_or_else(|| panic!("{what}: ball {} at ({sx:.1}, {sy:.1}) is not shown", b.ball));
            let rp = drawn_r(view.2) * (1.0 - 0.35 * g.sink);
            assert!(
                !shown.on_card && dmath::hypot(shown.s.0 - sx, shown.s.1 - sy) <= 1.5 && (shown.rp - rp).abs() <= 0.5,
                "{what}: ball {} is drawn as {shown:?}, not at ({sx:.2}, {sy:.2}) and {rp:.2} round (sunk {})",
                b.ball,
                g.sink
            );
            if std::ptr::eq(pic, &sunk) && b.ball == weak {
                sinks.push(g.sink);
            }
            seen += 1;
        }
        for shown in &lit.balls {
            assert!(
                w.balls.iter().any(|b| b.ball == shown.ball),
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
    assert!(sinks.contains(&SINK), "the weakened ball {weak} sinks {sinks:?}");
}

/// The sample's first state `open` (a ball frozen, domed, weakened) that lasts half a bar or more: its match, its ball,
/// and when it starts and ends (the status `close` on its ball after it, else the ball's pop, else never). Where
/// `ended`, one that `close` ends, with its ball standing a quarter of a bar on from then.
fn first_state(open: StatusKind, close: StatusKind, ended: bool) -> (usize, usize, f64, f64) {
    (MATCHES.iter().enumerate())
        .find_map(|(j, m)| {
            let statuses = || m.turns.iter().flat_map(|turn| &turn.status);
            let pop = |ball: usize, after: f64| {
                (m.turns.iter().flat_map(|turn| &turn.hits))
                    .filter(|h| h.ball == ball && h.popped && h.t > after)
                    .map(|h| h.t)
                    .fold(f64::INFINITY, f64::min)
            };
            statuses().filter(|st| st.what == open).find_map(|st| {
                let shut = (statuses())
                    .filter(|e| e.ball == st.ball && e.what == close && e.t > st.t)
                    .map(|e| e.t)
                    .fold(f64::INFINITY, f64::min);
                let (popped, bar) = (pop(st.ball, st.t), m.clock.bar);
                let t1 = shut.min(popped);
                let lasts = t1 - st.t >= bar / 2.0;
                let ends = !ended || (shut.is_finite() && popped > shut + bar / 4.0);
                (lasts && ends).then_some((j, st.ball, st.t, t1))
            })
        })
        .unwrap_or_else(|| panic!("no {open:?} in the sample"))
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
    fly(&mut arr, &Draw { pic, p, view }, k, &Struck::default());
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
    // side colours [24, 20, 30] and [250, 246, 236] mid-flight, at the zooms 1.0 and 0.66 (a wide view of the follow
    // cam's): the core >= 235 luma; the halo 2 to 4 px off it (where it lies on paper) differs from the paper beside it
    // by >= 25 levels
    let m = trumpet_tuba();
    let art = BarArt {
        colors: [[24, 20, 30], [250, 246, 236]],
        ..art(30)
    };
    let pic = picture_of(m.clone(), art);
    for side in [Side::A, Side::B] {
        for (z, least) in [(1.0, 10), (0.66, 6)] {
            let (core, halo, beside) = shot_against_paper(&pic, &m, side, z);
            assert!(core.len() >= least, "{side:?} at {z}: {} pixels of core", core.len());
            assert!(
                mean(&core) >= 235.0,
                "{side:?} at {z}: the core's luma {:.1}",
                mean(&core)
            );
            assert!(
                halo.len() >= 20 && beside.len() >= 40,
                "{side:?} at {z}: {} halo pixels, {} beside",
                halo.len(),
                beside.len()
            );
            let (halo, beside) = (mean(&halo), mean(&beside));
            assert!(
                (halo - beside).abs() >= 25.0,
                "{side:?} at {z}: the halo's luma {halo:.1}, the paper beside it {beside:.1}"
            );
        }
    }
}

/// A shot of `side`'s light against the paper it flies over, mid-flight ([`mid_flight`]), in the picture through a
/// view at the zoom `z` centred on its head, as lumas: its core (the pixels within 30 px of the head its light alone
/// lights white-hot, luma >= 235); its halo (the paper within 36 px of the head 2 to 4 px off the core); and the paper
/// beside the head, 16 to 30 px to either side of its way and at most 12 px along it, where its light alone does not
/// reach.
fn shot_against_paper(pic: &BarPicture, m: &Match, side: Side, z: f64) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let (k, p, head, dir) = mid_flight(m, side);
    let view = (head.0, head.1, z);
    let light = shot_light(pic, k, p, view);
    let (img, _) = pic.draw(p, view);
    let printed = printed(pic).view(view);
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
    let printed = printed(&pic).view(view);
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
        let printed = printed(&pic).view(view);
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
fn a_shot_of_no_size_still_ends() {
    // a look of size 0 mid-flight: its light is filed (its head's light and glow, and no glow along its trail, which
    // would lie no way apart) and drawn without end or a number that is none
    let m = trumpet_tuba();
    let mut pic = picture_of(m.clone(), art(30));
    pic.scene.looks[0].size = 0.0;
    let (k, p, head, _) = mid_flight(&m, Side::A);
    let view = (head.0, head.1, 1.0);
    let d = Draw { pic: &pic, p, view };
    let (mut heads, mut emitters, mut glows) = (Vec::new(), Vec::new(), Vec::new());
    shots::lights(&d, k, &Struck::default(), &mut heads, &mut emitters, &mut glows);
    assert_eq!(
        glows.len(),
        heads.len(),
        "a glow for each head and none along the trail"
    );
    assert!(shot_light(&pic, k, p, view).data.iter().all(|v| v.is_finite()));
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

// The specials in light (Task V6).

/// The forms whose specials have a sight of their own ([`sights`]); the rest are their shots' and their balls'.
const SIGHTS: [Form; 9] = [
    Form::Beam,
    Form::Wave,
    Form::EveryBall,
    Form::Crash,
    Form::BigRing,
    Form::Freeze,
    Form::Cover,
    Form::Shield,
    Form::Trap,
];

/// How many pixels of `arr` are lit: a channel over 40.
fn lit_px(arr: &Img<f32>) -> usize {
    arr.data.chunks(3).filter(|c| c.iter().any(|&v| v > 40.0)).count()
}

#[test]
fn every_special_shows_in_light() {
    // each kit's specials against TUBA, picked as every_fighter_draws picks them (two a side, at its tempo and seed):
    // each one of a form with a sight of its own (a beam, a wave, every ball, a crash, a big ring, a freeze, a cover, a
    // shield, a trap) adds light into a black picture through the whole page at some sixteenth from its aim to a bar
    // after its end (20 pixels or more with a channel over 40), but for a freeze that froze no ball, a shield that
    // domed none and a trap that caught none, which have nothing to show; at least 7 of the 9 forms seen
    let tuba = kit("TUBA").expect("TUBA");
    let (mut seen, mut dark, mut turns) = (BTreeSet::new(), Vec::new(), 0);
    for (i, fighter) in KITS.iter().enumerate() {
        let m = Arc::new(play(fighter, tuba, 2, TEMPOS[i % TEMPOS.len()], 3000 + i as u64));
        let pic = picture_of(m.clone(), art(30));
        let sixteenth = m.clock.bar / 16.0;
        let fired: Vec<&Turn> = turn_shots(&m)
            .filter(|turn| turn.side == Side::A && matches!(turn.play, Play::Special { .. }))
            .collect();
        for turn in fired {
            let Some(form) = form_of(turn).filter(|form| SIGHTS.contains(form)) else {
                continue;
            };
            let k = (m.turns.iter()).position(|t| t.n == turn.n).expect("the turn");
            let took = |what: StatusKind| turn.status.iter().any(|st| st.what == what);
            let shows_something = match form {
                Form::Freeze => took(StatusKind::Frozen),
                Form::Shield => took(StatusKind::Shield),
                Form::Trap => took(StatusKind::Pending),
                _ => true,
            };
            let shows = (0_u32..)
                .map(|j| turn.t_aim + f64::from(j) * sixteenth)
                .take_while(|&p| p < turn.t_end + m.clock.bar)
                .any(|p| lit_px(&sight_on(&pic, k, p, WHOLE, 0.0)) >= 20);
            turns += 1;
            if shows {
                seen.insert(format!("{form:?}"));
            } else if shows_something {
                dark.push(format!("{}: turn {} ({form:?})", name(&m), turn.n));
            }
        }
    }
    assert!(dark.is_empty(), "no light from {dark:?}");
    assert!(seen.len() >= 7, "{turns} turns, forms seen {seen:?}");
}

#[test]
fn a_falling_shot_and_a_trap_give_light() {
    // half an eighth before each hit of the sample's first every ball, and before the one of its first crash: over the
    // spot the shot falls onto a head's light over the page, and round each of an every ball's a glow 1.4 times the
    // size it is drawn at, as a shot's head has; a crash's has none (it would wash out a shot so big). The sample's
    // first trap that caught a ball gives a light over that ball as it snaps shut, weaker halfway through the eighth it
    // takes, gone after it
    for form in [Form::EveryBall, Form::Crash] {
        let (j, k) = first_special(form, |turn| turn.hits.iter().any(|h| h.t >= turn.t_one));
        let pic = picture_in(j, MOOD);
        let (m, turn) = (pic.record(), &pic.record().turns[k]);
        let mut lands: Vec<f64> = turn.hits.iter().map(|h| h.t).filter(|&t| t >= turn.t_one).collect();
        if form == Form::Crash {
            lands = vec![turn.t_one];
        }
        for t in lands {
            let d = Draw {
                pic: &pic,
                p: t - m.clock.bar / 16.0,
                view: WHOLE,
            };
            let (w, falls, mut glows) = (World::new(&d, None), specials::falls(&d, k), Vec::new());
            w.glows(&mut glows);
            assert!(
                !falls.is_empty(),
                "{} turn {}: nothing falls before {t}",
                name(m),
                turn.n
            );
            for fall in falls {
                let (c, size) = fall.seen(&d);
                let head = (w.heads.iter()).any(|e| (e.at[0], e.at[1]) == fall.to && e.at[2] > HB && e.rgb[0] > 0.0);
                let glow = (glows.iter()).any(|g| (g.x, g.y) == c && (g.r - 1.4 * size).abs() < 1e-9 && g.inten > 0.0);
                assert!(
                    head && glow == (form == Form::EveryBall),
                    "{} turn {} before {t}: a light {head}, a glow {glow}",
                    name(m),
                    turn.n
                );
            }
        }
    }
    let caught = |turn: &Turn| turn.status.iter().find(|st| st.what == StatusKind::Pending).cloned();
    let (j, k) = first_special(Form::Trap, |turn| caught(turn).is_some());
    let pic = picture_in(j, MOOD);
    let (m, eighth) = (pic.record(), pic.record().clock.bar / 8.0);
    let st = caught(&m.turns[k]).expect("a caught ball");
    let over = [m.balls[st.ball].x, m.balls[st.ball].y, HB];
    let snap = |u: f64| -> f64 {
        let d = Draw {
            pic: &pic,
            p: st.t + u * eighth,
            view: WHOLE,
        };
        let emitters = World::new(&d, None).emitters;
        (emitters.iter().filter(|e| e.at == over && e.r == 50.0))
            .map(|e| e.rgb.iter().sum::<f64>())
            .sum()
    };
    let (shut, half, after) = (snap(0.0), snap(0.5), snap(1.0));
    assert!(
        shut > half && half > 0.0 && after == 0.0,
        "{} turn {}: the snap's light {shut:.2}, then {half:.2}, then {after:.2}",
        name(m),
        m.turns[k].n
    );
}

/// The sample's lights-out: its match and its turn.
fn lights_out() -> (usize, usize) {
    (MATCHES.iter().enumerate())
        .find_map(|(j, m)| {
            (m.turns.iter())
                .position(|turn| trick_of(m, turn) == Some(Trick::LightsOut))
                .map(|k| (j, k))
        })
        .expect("a lights-out in the sample")
}

/// The mean luma of `img`.
fn mean_luma(img: &Rgb8) -> f64 {
    img.data.chunks(3).map(luma).sum::<f64>() / (img.w * img.h) as f64
}

/// A lights-out at the sample's fastest tempo, where its dark comes and goes in the fewest frames: its match, BASS
/// CLARINET's against TUBA, and its turn, which lands a hit on its one and is not the K.O.'s.
fn fast_lights_out() -> (Arc<Match>, usize) {
    let [a, b] = ["BASS CLARINET", "TUBA"].map(|fighter| kit(fighter).expect(fighter));
    (3000..3100)
        .find_map(|seed| {
            let m = play(a, b, 2, TEMPOS[TEMPOS.len() - 1], seed);
            let k = m.turns.iter().position(|turn| {
                trick_of(&m, turn) == Some(Trick::LightsOut)
                    && m.ko_turn != Some(turn.n)
                    && turn.hits.iter().any(|h| h.t == turn.t_one)
            })?;
            Some((Arc::new(m), k))
        })
        .expect("a lights-out")
}

#[test]
fn lights_out_dims_without_a_flash() {
    // a lights-out at the fastest tempo, at 30 and 60 fps. Its dark (World::dim) at every frame from a beat before its
    // aim to a beat after it is gone: none at first, whole in the middle, none at last, and from one frame to the next
    // never more than the steepest step of an ease over three beats. Then the frames drawn where something starts or
    // changes the fastest: round its aim, halfway in, from its one to the end of its hit stop, and halfway out. The
    // mean luma of each is within 8 levels of that of the frame before; and the page's median luma just before the
    // one, at full dark, is at most 0.4 of its median just before the aim. (A frame is a function of its time, so each
    // is drawn once and serves both rates: every other frame at 60 fps is one at 30)
    let (m, k) = fast_lights_out();
    let turn = &m.turns[k];
    let beat = m.clock.bar / 4.0;
    let pic = picture_of(m.clone(), art(60));
    let gone = turn.t_one + 5.0 * beat;
    for fps in [30.0, 60.0] {
        let dims: Vec<f64> = (((turn.t_aim - beat) * fps) as usize..=((gone + beat) * fps) as usize)
            .map(|f| {
                let p = picture_time(&m, f as f64 / fps);
                let d = Draw {
                    pic: &pic,
                    p,
                    view: WHOLE,
                };
                specials::dim(&d, &[])
            })
            .collect();
        assert!(
            dims[0] == 0.0 && dims.contains(&1.0) && dims[dims.len() - 1] == 0.0,
            "{fps} fps: the dark comes and goes as {dims:?}"
        );
        let step = dims.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f64::max);
        let steepest = 1.875 / (3.0 * beat * fps);
        assert!(
            step <= steepest + 1e-9,
            "{fps} fps: the dark steps {step:.3} in a frame"
        );
    }
    // the frames at 60 fps from two before the one at 30 nearest `from` to two after the one nearest `to`
    let drawn = |from: f64, to: f64| -> Vec<(f64, Rgb8)> {
        let near = |t: f64| 2 * (t * 30.0).round() as usize;
        (near(from) - 2..=near(to) + 2)
            .map(|f| f as f64 / 60.0)
            .map(|t| (t, pic.at(t).0))
            .collect()
    };
    let (halfway_in, halfway_out) = (turn.t_aim + 1.5 * beat, turn.t_one + 3.5 * beat);
    let aim = drawn(turn.t_aim, turn.t_aim);
    let one = drawn(turn.t_one, turn.t_one + beat / 4.0);
    for frames in [
        &aim,
        &drawn(halfway_in, halfway_in),
        &one,
        &drawn(halfway_out, halfway_out),
    ] {
        let means: Vec<(f64, f64)> = frames.iter().map(|(t, img)| (*t, mean_luma(img))).collect();
        for (fps, every) in [(60, 1), (30, 2)] {
            let shown: Vec<(f64, f64)> = means.iter().copied().step_by(every).collect();
            for w in shown.windows(2) {
                let [(t0, before), (t, mean)] = [w[0], w[1]];
                assert!(
                    (mean - before).abs() <= 8.0,
                    "{fps} fps: the mean luma {before:.1} at {t0:.3} s, {mean:.1} at {t:.3} s"
                );
            }
        }
    }
    let median = |(t, img): &(f64, Rgb8)| page_stats(img, pic.camera(*t)).median;
    let (before, full) = (median(&aim[0]), median(&one[0]));
    assert!(
        full <= 0.4 * before,
        "the page's median luma {full:.1} at full dark, {before:.1} before it"
    );
}

/// The whole of a lights-out's turn, drawn: every frame of the fastest one from a beat before its aim to a beat after
/// its dark has gone, at 60 fps, and every other one at 30; from each to the next the mean luma moves at most 8 levels.
/// So nothing else the turn draws flashes either, between the moments `lights_out_dims_without_a_flash` draws. (The
/// biggest step, 7.7 levels at 30 fps, is no light's: it is the camera at the aim, gliding out over the dark desk.)
/// Ignored for its time: it draws some 230 whole frames, half a minute's work. Run it by hand after a change to what
/// such a turn draws (`-- --ignored --nocapture` tells its numbers).
#[test]
#[ignore = "draws a whole turn, some 230 frames; the quick test draws its fastest moments"]
fn a_whole_lights_out_never_flashes() {
    let (m, k) = fast_lights_out();
    let (turn, beat) = (&m.turns[k], m.clock.bar / 4.0);
    let pic = picture_of(m.clone(), art(60));
    let (from, to) = (turn.t_aim - beat, turn.t_one + 6.0 * beat);
    let frames = 2 * (from * 30.0) as usize..=2 * (to * 30.0).ceil() as usize;
    let means: Vec<(f64, f64)> = frames
        .map(|f| f as f64 / 60.0)
        .map(|t| (t, mean_luma(&pic.at(t).0)))
        .collect();
    let (dark, light) = (means.iter()).fold((f64::MAX, 0.0_f64), |(lo, hi), &(_, v)| (lo.min(v), hi.max(v)));
    println!("the mean luma from {dark:.1} to {light:.1}");
    for (fps, every) in [(60, 1), (30, 2)] {
        let shown: Vec<(f64, f64)> = means.iter().copied().step_by(every).collect();
        let (step, t) = (shown.windows(2))
            .map(|w| ((w[1].1 - w[0].1).abs(), w[1].0))
            .fold((0.0, 0.0), |worst, now| if now.0 > worst.0 { now } else { worst });
        println!(
            "{fps} fps: {} frames, a step of {step:.2} levels at the most, at {t:.3} s (the aim {:.3}, the one {:.3})",
            shown.len(),
            turn.t_aim,
            turn.t_one
        );
        assert!(
            step <= 8.0,
            "{fps} fps: the mean luma moves {step:.1} levels at {t:.3} s"
        );
    }
}

/// The kit's glass ball `ball` at the picture time `p` (seen through the whole page), while it stands on the page.
fn glass_of(pic: &BarPicture, p: f64, ball: usize) -> Option<Ball> {
    let d = Draw { pic, p, view: WHOLE };
    let w = World::new(&d, None);
    let glass = balls::glass(&w, &w.balls, &pic.kit_view(WHOLE));
    (w.balls.iter().zip(glass)).find_map(|(b, g)| (b.ball == ball).then_some(g))
}

#[test]
fn a_lights_out_dims_the_shooters_glow() {
    // carried V9 review M6: the kit's glass glows in its own post chain, so a lights-out dims it through the glow the
    // page gives the kit. At the sample's lights-out's full dark (World::dim 1, from the third beat of its aim bar),
    // its shooter's glass glows (GLOW) as much as it shoots (balls::shooting) times 1 - 0.75 dim, a quarter, and its
    // light on the page (its emitter) a quarter as strong as it is in the light; before the turn aims nothing is dimmed
    let (j, k) = lights_out();
    let m = Arc::new(MATCHES[j].clone());
    let turn = &m.turns[k];
    let ball = turn.ball.expect("a shooter");
    let pic = picture_of(m.clone(), art(30));
    let beat = m.clock.bar / 4.0;
    let before = Draw {
        pic: &pic,
        p: turn.t_aim - 1e-3,
        view: WHOLE,
    };
    assert_eq!(World::new(&before, None).dim, 0.0);
    let p = turn.t_aim + 3.5 * beat;
    let d = Draw {
        pic: &pic,
        p,
        view: WHOLE,
    };
    let w = World::new(&d, None);
    let g = balls::shooting(&d, ball);
    let glass = glass_of(&pic, p, ball).expect("the shooter stands");
    assert!(
        w.dim == 1.0 && g == 1.0 && (glass.glow - 0.25 * GLOW * g).abs() < 1e-12,
        "at {p}: dim {}, shooting {g}, its glass glows {}",
        w.dim,
        glass.glow
    );
    let at = (m.balls[ball].x, m.balls[ball].y);
    let full = lifted(pic.art.colors[m.balls[ball].side.index()].map(f64::from)).map(|c| c / 255.0 * 0.22 * g);
    let shooter = (w.emitters.iter())
        .find(|e| e.r == 50.0 && e.at[0] == at.0 && e.at[1] == at.1)
        .unwrap_or_else(|| panic!("no light from the shooter: {:?}", w.emitters));
    assert!(
        (shooter.rgb.iter().zip(full)).all(|(&c, f)| (c - 0.25 * f).abs() < 1e-12),
        "the shooter's light {:?}, {full:?} in the light",
        shooter.rgb
    );
}

#[test]
fn the_glass_wears_the_turn_and_the_states() {
    // carried V9 review M1 and M3, in balls::glass: a shooter glows from its turn's aim to an eighth after its one, in
    // and out over a sixteenth (none a hair outside, all of GLOW a sixteenth inside, between on the way in and out); a
    // frozen ball is tinted FROST and a weakened one sunk SINK, each coming in over the eighth from its status and
    // going out over the eighth from the status that ends it (a thaw, a recovery): none before or after, all of it
    // between, part of it on the way in and out, and never more than an ease's step from one millisecond to the next as
    // it ends
    let pic = picture_in(0, MOOD);
    let m = pic.record();
    let (bar, s16) = (m.clock.bar, m.clock.bar / 16.0);
    let turn = (m.turns.iter().skip(2))
        .find(|turn| turn.ball.is_some() && turn.aim.is_some())
        .expect("a shot");
    let ball = turn.ball.expect("a shooter");
    let glow = |p: f64| glass_of(&pic, p, ball).expect("the shooter stands").glow / GLOW;
    let end = turn.t_one + bar / 8.0;
    for (p, want) in [
        (turn.t_aim - 1e-3, Some(0.0)),
        (turn.t_aim + s16 / 2.0, None),
        (turn.t_aim + s16 + 1e-3, Some(1.0)),
        ((turn.t_aim + turn.t_one) / 2.0, Some(1.0)),
        (end - s16 - 1e-3, Some(1.0)),
        (end - s16 / 2.0, None),
        (end + 1e-3, Some(0.0)),
    ] {
        let g = glow(p);
        match want {
            Some(v) => assert_eq!(g, v, "turn {} at {p}: its shooter glows {g}", turn.n),
            None => assert!(g > 0.05 && g < 0.95, "turn {} at {p}: its shooter glows {g}", turn.n),
        }
    }
    // how far a state has come in on a ball: its sink over SINK, or how far its tint has gone toward FROST
    let frost = |b: &Ball| b.tint.map_or(0.0, |t| (t[2] - 1.0) / (FROST[2] - 1.0));
    let sink = |b: &Ball| b.sink / SINK;
    for (open, close, how) in [
        (StatusKind::Frozen, StatusKind::Thawed, &frost as &dyn Fn(&Ball) -> f64),
        (StatusKind::Weakened, StatusKind::Recovered, &sink),
    ] {
        let (j, ball, t0, t1) = first_state(open, close, true);
        let pic = picture_in(j, MOOD);
        let eighth = pic.record().clock.bar / 8.0;
        let state = |p: f64| how(&glass_of(&pic, p, ball).unwrap_or_else(|| panic!("ball {ball} stands at {p}")));
        for (p, want) in [
            (t0 - 1e-3, Some(0.0)),
            (t0 + eighth / 2.0, None),
            (t0 + eighth + 1e-3, Some(1.0)),
            (t1 - 1e-3, Some(1.0)),
            (t1 + eighth / 2.0, None),
            (t1 + eighth + 1e-3, Some(0.0)),
        ] {
            let v = state(p);
            match want {
                Some(w) => assert!(
                    (v - w).abs() < 1e-9,
                    "{open:?} ball {ball} from {t0} to {t1}: {v} at {p}"
                ),
                None => assert!(
                    v > 0.05 && v < 0.95,
                    "{open:?} ball {ball} from {t0} to {t1}: {v} at {p}"
                ),
            }
        }
        // no snap as it ends: an ease's steepest is 1.875 an eighth
        let step = 1.875 * 1e-3 / eighth + 1e-9;
        let mut last = state(t1 - 0.01);
        for q in 1..=20 {
            let p = t1 - 0.01 + f64::from(q) * 1e-3;
            let v = state(p);
            assert!((v - last).abs() <= step, "{open:?} ball {ball}: {last} to {v} at {p}");
            last = v;
        }
        // the tint is FROST's every channel the same share of the way
        if open == StatusKind::Frozen {
            let b = glass_of(&pic, t1 + eighth / 2.0, ball).expect("the ball stands");
            let t = b.tint.expect("a tint on the way out");
            let k = frost(&b);
            assert!(
                (0..3).all(|c| (t[c] - (1.0 + (FROST[c] - 1.0) * k)).abs() < 1e-9),
                "{t:?} at {k}"
            );
        }
    }
}

/// The kit's ball art of a side in `color` and `dark` with a horn of `metal` in its glass, a third as high as it is
/// long, or with nothing in it.
fn horn_in(color: [u8; 3], dark: [u8; 3], metal: Option<[f64; 3]>) -> BallArt {
    let (x, y) = if metal.is_some() { (0.6, 0.2) } else { (1e-3, 1e-3) };
    BallArt {
        look: Box::new(DefaultLook),
        mesh: Mesh {
            faces: vec![Face {
                p: vec![[-x, -y, 0.0], [x, -y, 0.0], [x, y, 0.0], [-x, y, 0.0]],
                n: [0.0, 0.0, 1.0],
                rgb: metal.unwrap_or(color.map(f64::from)),
                two: true,
                emit: false,
                gid: 2,
                spec: 0.0,
            }],
        },
        color,
        dark,
        view: (0.0, 0.0, 0.0),
    }
}

#[test]
fn an_instrument_reads_in_its_ball_while_it_glows() {
    // the shooter glows, and the instrument in it still reads: at the follow cam's zooms, in the glass of a gold, a
    // cream and a white side, whose glass is the palest, an instrument near its side's own colour stands out from the
    // glass (the mean distance in colour between the pixels it is drawn on and the same ball's with nothing in it) at
    // 0.8 or more of what it does while the ball rests; and the glass is 15 levels or more brighter than at rest, so
    // the shooter still shows
    let m = Arc::new(MATCHES[0].clone());
    let turn = (m.turns.iter().skip(2))
        .find(|turn| turn.ball.is_some() && turn.aim.is_some())
        .expect("a shot");
    let ball = turn.ball.expect("a shooter");
    let (x, y) = (m.balls[ball].x, m.balls[ball].y);
    // just before it aims, and as soon as it glows all it does: its shot has not left yet
    let (rest, aims) = (turn.t_aim - 1e-3, turn.t_aim + m.clock.bar / 16.0 + 1e-3);
    for (side, color, dark, metal) in [
        ("gold", [255, 214, 60], [168, 124, 18], [214.0, 164.0, 52.0]),
        ("cream", [244, 228, 190], [166, 146, 104], [178.0, 116.0, 58.0]),
        ("white", [222, 232, 246], [120, 134, 162], [150.0, 160.0, 176.0]),
    ] {
        let of = |metal: Option<[f64; 3]>| {
            let sides = BarArt {
                colors: [color; 2],
                darks: [dark; 2],
                ..art(30)
            };
            let balls = [horn_in(color, dark, metal), horn_in(color, dark, metal)];
            BarPicture::new(m.clone(), sides, balls).expect("a kit")
        };
        let (with, without) = (of(Some(metal)), of(None));
        for z in [0.5, 0.66, 0.9] {
            let draw = |pic: &BarPicture, p: f64| pic.draw(p, (x, y, z)).0;
            let [at_rest, glows] = [rest, aims].map(|p| (draw(&with, p), draw(&without, p)));
            // the ball inside its rim
            let inner = drawn_r(z) - 3.0;
            let inside: Vec<(usize, usize)> = (0..H)
                .flat_map(|sy| (0..W).map(move |sx| (sx, sy)))
                .filter(|&(sx, sy)| dmath::hypot(sx as f64 + 0.5 - 180.0, sy as f64 + 0.5 - 320.0) < inner)
                .collect();
            let far = |(a, b): &(Rgb8, Rgb8), (sx, sy): (usize, usize)| -> f64 {
                let by = |c: usize| f64::from(a.px(sx, sy)[c]) - f64::from(b.px(sx, sy)[c]);
                (0..3).map(|c| by(c) * by(c)).sum::<f64>().sqrt()
            };
            let on: Vec<(usize, usize)> = inside.iter().copied().filter(|&q| far(&at_rest, q) > 12.0).collect();
            let stands = |two: &(Rgb8, Rgb8)| on.iter().map(|&q| far(two, q)).sum::<f64>() / on.len() as f64;
            let (resting, glowing) = (stands(&at_rest), stands(&glows));
            let light =
                |img: &Rgb8| inside.iter().map(|&(sx, sy)| luma(img.px(sx, sy))).sum::<f64>() / inside.len() as f64;
            let up = light(&glows.1) - light(&at_rest.1);
            assert!(
                on.len() >= 40 && resting >= 40.0 && glowing >= 0.8 * resting && up >= 15.0,
                "a {side} side at z {z}: the instrument stands out by {resting:.0} at rest and {glowing:.0} while its \
                 ball glows ({} pixels), the glass {up:.0} brighter",
                on.len()
            );
        }
    }
}

#[test]
fn a_shield_is_a_glass_dome() {
    // the sample's first dome that stands half a bar or more, two and three and a half eighths after it goes up,
    // through a view a pixel a unit on its ball, against the same frame of the match without that dome: light on a ring
    // round the ball at 1.25 drawn radii (from 1.18 to 1.32 its mean luma up 15 levels at the least), the ball seen
    // through it (its mean luma within 0.7 drawn radii moving 12 levels at the most), and the ball still in Lit.balls
    // where the page puts it
    let (j, ball, t0, t1) = first_state(StatusKind::Shield, StatusKind::ShieldBroken, false);
    let m = MATCHES[j].clone();
    let mut bare = m.clone();
    for turn in &mut bare.turns {
        turn.status.retain(|st| {
            let dome = st.what == StatusKind::Shield && st.t == t0;
            let broke = st.what == StatusKind::ShieldBroken && st.t == t1;
            !(st.ball == ball && (dome || broke))
        });
    }
    let (domed, plain) = (
        picture_of(Arc::new(m.clone()), art(30)),
        picture_of(Arc::new(bare), art(30)),
    );
    let eighth = m.clock.bar / 8.0;
    let (x, y) = (m.balls[ball].x, m.balls[ball].y);
    let view = (x, y, 1.0);
    let (c, rp) = (to_screen(view, x, y), drawn_r(1.0));
    let mean_within = |img: &Rgb8, lo: f64, hi: f64| {
        let (mut sum, mut n) = (0.0, 0);
        for sy in 0..H {
            for sx in 0..W {
                let r = dmath::hypot(sx as f64 + 0.5 - c.0, sy as f64 + 0.5 - c.1) / rp;
                if (lo..=hi).contains(&r) {
                    sum += luma(img.px(sx, sy));
                    n += 1;
                }
            }
        }
        sum / f64::from(n.max(1))
    };
    for p in [t0 + 2.0 * eighth, t0 + 3.5 * eighth] {
        let (lit, without) = (domed.lit(p, None, view), plain.lit(p, None, view));
        let shown = (lit.balls.iter())
            .find(|s| s.ball == ball && !s.on_card)
            .unwrap_or_else(|| panic!("at {p} the domed ball {ball} is not shown"));
        assert!(
            dmath::hypot(shown.s.0 - c.0, shown.s.1 - c.1) <= 1.5,
            "at {p} the domed ball is drawn at {:?}",
            shown.s
        );
        let ring = mean_within(&lit.img, 1.18, 1.32) - mean_within(&without.img, 1.18, 1.32);
        let inside = mean_within(&lit.img, 0.0, 0.7) - mean_within(&without.img, 0.0, 0.7);
        assert!(
            ring >= 15.0 && inside.abs() <= 12.0,
            "{} at {p}: the ring at 1.25 radii {ring:+.1} levels, the ball {inside:+.1}",
            name(&m)
        );
    }
}

/// A flat picture, every channel at `v`.
fn flat(v: f32) -> Img<f32> {
    Img::from_vec(W, H, 3, vec![v; W * H * 3])
}

/// The pixels of a frame whose middles lie from `lo` to `hi` pixels from the screen point `c`.
fn ring_px(c: (f64, f64), lo: f64, hi: f64) -> impl Iterator<Item = (usize, usize)> {
    (0..H)
        .flat_map(|y| (0..W).map(move |x| (x, y)))
        .filter(move |&(x, y)| (lo..=hi).contains(&dmath::hypot(x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1)))
}

/// The match `m` with the states `worn` (each its time, its ball and what), as its first turn's, and its picture.
fn wearing(m: &Match, worn: &[(f64, usize, StatusKind)]) -> BarPicture {
    let mut m = m.clone();
    let new = worn.iter().map(|&(t, ball, what)| Status { t, ball, what });
    m.turns[0].status.extend(new);
    picture_of(Arc::new(m), art(30))
}

/// What the balls standing on the page wear over their glass ([`balls::states`]) at the picture time `p` through
/// `view`, alone, on a flat picture at `on`.
fn worn_on(pic: &BarPicture, p: f64, view: (f64, f64, f64), on: f32) -> Img<f32> {
    let d = Draw { pic, p, view };
    let mut arr = flat(on);
    let w = World::new(&d, None);
    balls::states(&mut arr, &w, &w.balls);
    arr
}

/// The luma of the paper of the flat pictures that stand for the page.
const PAPER: f64 = 210.0;

#[test]
fn what_a_ball_wears_reads_on_glass_and_paper() {
    // a ball frozen, shielded and with a charge left on it a quarter of a bar before, as the balls land, through a view
    // at z 0.66 on it, what it wears alone: round the ball, on paper, it has a dark edge (12 pixels or more from 1.02
    // to 1.9 drawn radii out 40 levels darker than the paper) and stands lit (12 or more 8 levels brighter); over the
    // ball it is seen through (within half the radius 0.6 or more of what lies under it still shows, from what is left
    // there of the step from black to white), so the fighter reads. HP given back half a beat before is light alone, no
    // dark edge: 200 pixels or more of its ring and its sharp 20 levels brighter than the paper. A weakened ball wears
    // nothing: its glass shrinks
    let m = trumpet_tuba();
    let (p, t) = (m.turns[0].t_aim, m.turns[0].t_aim - m.clock.bar / 4.0);
    let healed = StatusKind::Healed(80.0);
    let (x, y) = (m.balls[1].x, m.balls[1].y);
    let view = (x, y, 0.66);
    let (c, r) = (to_screen(view, x, y), drawn_r(0.66));
    for what in [StatusKind::Frozen, StatusKind::Shield, StatusKind::Pending, healed] {
        let t = if what == healed { p - m.clock.bar / 8.0 } else { t };
        let pic = wearing(&m, &[(t, 1, what)]);
        let paper = worn_on(&pic, p, view, PAPER as f32);
        let round = |keep: &dyn Fn(f64) -> bool| {
            ring_px(c, 1.02 * r, 1.9 * r)
                .filter(|&(x, y)| keep(luma_f(&paper, x, y) - PAPER))
                .count()
        };
        let (dark, lit, bright) = (round(&|v| v <= -40.0), round(&|v| v >= 8.0), round(&|v| v >= 20.0));
        assert!(
            if what == healed {
                bright >= 200
            } else {
                dark >= 12 && lit >= 12
            },
            "{what:?}: {dark} dark pixels, {lit} lit, {bright} of them 20 levels"
        );
        let (black, white) = (worn_on(&pic, p, view, 0.0), worn_on(&pic, p, view, 255.0));
        let left: Vec<f64> = ring_px(c, 0.0, 0.5 * r)
            .map(|(x, y)| (luma_f(&white, x, y) - luma_f(&black, x, y)) / 255.0)
            .collect();
        assert!(mean(&left) >= 0.6, "{what:?}: {:.2} of the ball shows", mean(&left));
    }
    let weak = wearing(&m, &[(t, 1, StatusKind::Weakened)]);
    assert!(
        worn_on(&weak, p, view, 0.0).data.iter().all(|&v| v == 0.0),
        "a weakened ball wears something"
    );
}

#[test]
fn what_a_ball_wears_fits_its_glass() {
    // a ball weakened and shielded at once, through a view at z 1.6 on it: the kit draws its glass shrunk by 0.35 of
    // its sink (as kit_balls_sit_where_the_page_puts_them checks), and its dome with it: the dome's dark edge (40
    // levels darker than the paper) reaches that much less far out than a plain ball's, within a pixel
    let m = trumpet_tuba();
    let (p, t) = (m.turns[0].t_aim, m.turns[0].t_aim - m.clock.bar / 4.0);
    let (x, y) = (m.balls[1].x, m.balls[1].y);
    let view = (x, y, 1.6);
    let (c, r) = (to_screen(view, x, y), drawn_r(1.6));
    let edge = |worn: &[(f64, usize, StatusKind)]| {
        let arr = worn_on(&wearing(&m, worn), p, view, PAPER as f32);
        (ring_px(c, 0.0, 2.0 * r))
            .filter(|&(x, y)| luma_f(&arr, x, y) <= PAPER - 40.0)
            .map(|(x, y)| dmath::hypot(x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1))
            .fold(0.0, f64::max)
    };
    let (dome, weak) = ((t, 1, StatusKind::Shield), (t, 1, StatusKind::Weakened));
    let (plain, sunk) = (edge(&[dome]), edge(&[dome, weak]));
    let shrunk = 1.25 * r * 0.35 * SINK;
    assert!(
        plain > 1.25 * r && (plain - sunk - shrunk).abs() <= 1.0,
        "the dome's edge {plain:.1} px out round a plain ball, {sunk:.1} round a weakened one (shrunk by {shrunk:.1})"
    );
}

#[test]
fn a_dome_breaks_into_glass() {
    // a dome half an eighth after it broke, through a view at z 0.66 on its ball: its pieces have flown clear of where
    // it stood (12 pixels or more beyond 1.4 drawn radii 40 levels darker than the paper, their edges); and from an
    // eighth after it broke nothing of it is left
    let m = trumpet_tuba();
    let (p, eighth) = (m.turns[0].t_aim, m.clock.bar / 8.0);
    let (x, y) = (m.balls[1].x, m.balls[1].y);
    let view = (x, y, 0.66);
    let (c, r) = (to_screen(view, x, y), drawn_r(0.66));
    let after = |u: f64| {
        let broke = p - u * eighth;
        let pic = wearing(
            &m,
            &[
                (broke - 2.0 * eighth, 1, StatusKind::Shield),
                (broke, 1, StatusKind::ShieldBroken),
            ],
        );
        worn_on(&pic, p, view, PAPER as f32)
    };
    let half = after(0.5);
    let flown = ring_px(c, 1.4 * r, 3.0 * r)
        .filter(|&(x, y)| luma_f(&half, x, y) <= PAPER - 40.0)
        .count();
    assert!(flown >= 12, "{flown} dark pixels of the pieces");
    assert!(
        after(1.0).data.iter().all(|&v| v == PAPER as f32),
        "the dome is still there"
    );
}

#[test]
fn what_a_ball_wears_dims_in_the_dark() {
    // the sample's lights-out, on a ball that stands through it: what a state puts on it (ice, a dome, a charge), alone
    // on black, gives at most 0.9 and at least 0.4 as much light at full dark as half a beat before the turn aims (at
    // the same place in the beat): what is solid of it dims with the ball, its own light shines on
    let (j, k) = lights_out();
    let m = &MATCHES[j];
    let (turn, beat) = (&m.turns[k], m.clock.bar / 4.0);
    let (day, dark) = (turn.t_aim - beat / 2.0, turn.t_aim + 3.5 * beat);
    let plain = picture_of(Arc::new(m.clone()), art(30));
    let stands = |p: f64| {
        let d = Draw {
            pic: &plain,
            p,
            view: WHOLE,
        };
        balls::on_page(&d).iter().map(|b| b.ball).collect::<Vec<_>>()
    };
    let later = stands(dark);
    let ball = (stands(day).into_iter()).find(|b| later.contains(b)).expect("a ball");
    let view = (m.balls[ball].x, m.balls[ball].y, 0.66);
    let bare = [day, dark].map(|p| worn_on(&plain, p, view, 0.0).data.iter().sum::<f32>());
    for what in [StatusKind::Frozen, StatusKind::Shield, StatusKind::Pending] {
        let pic = wearing(m, &[(day - 2.0 * beat, ball, what)]);
        let [day, dark] = [(day, bare[0]), (dark, bare[1])]
            .map(|(p, without)| f64::from(worn_on(&pic, p, view, 0.0).data.iter().sum::<f32>() - without));
        assert!(
            (0.4..=0.9).contains(&(dark / day)),
            "{what:?}: {dark:.0} in the dark, {day:.0} before"
        );
    }
}

/// The sample's first turn that fires a special of the form `form` which `ok` takes: its match and its turn.
fn first_special(form: Form, ok: impl Fn(&Turn) -> bool) -> (usize, usize) {
    (MATCHES.iter().enumerate())
        .find_map(|(j, m)| {
            (m.turns.iter())
                .position(|turn| form_of(turn) == Some(form) && ok(turn))
                .map(|k| (j, k))
        })
        .unwrap_or_else(|| panic!("no {form:?} in the sample"))
}

/// The turn `k`'s special's sight at the picture time `p` through `view`, with the shots it drops, alone on a flat
/// picture at `on`.
fn sight_on(pic: &BarPicture, k: usize, p: f64, view: (f64, f64, f64), on: f32) -> Img<f32> {
    let (d, mut arr) = (Draw { pic, p, view }, flat(on));
    let w = World::new(&d, None);
    sights(&mut arr, &w, k);
    specials::drops(&mut arr, &w, k);
    arr
}

/// The glyph of a shot alone on a flat picture at `on`, in `col`, as a special drops it: falling at the picture time
/// `p`, its middle and its size on the screen `at` ([`Fall::seen`]).
fn falling_glyph(on: f32, look: ShotLook, at: ((f64, f64), f64), p: f64, col: [f64; 3]) -> Img<f32> {
    let pose = Pose {
        big: true,
        ..Pose::of_shot(look, at.0, at.1, dmath::PI / 2.0, p)
    };
    let mut alone = flat(on);
    light_posed(&mut alone, look.glyph, pose, col, 1.0);
    alone
}

#[test]
fn a_falling_shot_is_seen_falling() {
    // every shot a crash or an every ball of the sample drops, its glyph alone as each frame of its fall at 30 fps
    // draws it through the follow cam's own view: no pixel of it (a channel over 60, drawn in white) lies over the desk
    // above the top bar, and from half way down none lies under the top bar or the beat dots
    let (mut n, mut bad) = (0, Vec::new());
    for (j, m) in MATCHES.iter().enumerate() {
        let drops: Vec<usize> = (0..m.turns.len())
            .filter(|&k| matches!(form_of(&m.turns[k]), Some(Form::Crash | Form::EveryBall)))
            .collect();
        if drops.is_empty() {
            continue;
        }
        let pic = picture_in(j, MOOD);
        for k in drops {
            let turn = &m.turns[k];
            let first = turn.t_one - m.clock.bar / 4.0;
            let last = (turn.hits.iter()).map(|h| h.t).fold(turn.t_one, f64::max);
            let frames = (first * 30.0).ceil() as usize..=(last * 30.0).ceil() as usize;
            let (mut hidden, mut desk, mut late) = (0, 0, 0);
            for t in frames.map(|f| f as f64 / 30.0) {
                let d = Draw {
                    pic: &pic,
                    p: picture_time(m, t),
                    view: pic.camera(t),
                };
                for fall in specials::falls(&d, k) {
                    let alone = falling_glyph(0.0, fall.look, fall.seen(&d), d.p, [255.0; 3]);
                    let top = (0..W * H)
                        .find(|i| alone.px(i % W, i / W).iter().any(|&v| v > 60.0))
                        .map_or(H, |i| i / W) as i32;
                    n += 1;
                    desk += usize::from(top < hud::TOP.0);
                    if fall.u >= 0.5 {
                        late += 1;
                        hidden += usize::from(top < hud::UNDER_DOTS);
                    }
                }
            }
            assert!(late > 0, "{}, turn {}: nothing falls", name(m), turn.n);
            if hidden + desk > 0 {
                bad.push(format!(
                    "{}, turn {} ({:?}): {hidden} of {late} late heads under the HUD, {desk} over the desk",
                    name(m),
                    turn.n,
                    form_of(turn).expect("a form")
                ));
            }
        }
    }
    assert!(n > 300, "{n} heads drawn");
    assert!(bad.is_empty(), "of {n} heads drawn:\n{}", bad.join("\n"));
}

#[test]
fn a_falling_shot_comes_down_onto_its_ball() {
    // the camera looks straight down, so a shot falls onto what it stays over: the sample's first every ball and its
    // first crash onto a ball, their sights alone on paper through a view at z 0.66 on the ball. At a half, three
    // quarters and nineteen twentieths of its fall its glyph stands on the ball's middle, smaller each time; and its
    // shadow (where the sight is 6 levels or more darker than the glyph alone on the paper, 100 pixels or more within
    // 50 of the ball) lies nearer to it each time (its middle by 3 pixels or more) and is darker (at its darkest by 8
    // levels or more). It lands about as big as the ball (its own size for an every ball's), and on its hit it is gone
    let onto = |turn: &Turn| turn.hits.iter().any(|h| h.t == turn.t_one);
    for form in [Form::EveryBall, Form::Crash] {
        let (j, k) = first_special(form, onto);
        let pic = picture_in(j, MOOD);
        let m = pic.record();
        let (turn, falls_for) = (&m.turns[k], m.clock.bar / 4.0);
        let ball = (turn.hits.iter()).find(|h| h.t == turn.t_one).expect("a hit").ball;
        let on = (m.balls[ball].x, m.balls[ball].y);
        let view = (on.0, on.1, 0.66);
        let c = to_screen(view, on.0, on.1);
        let col = lifted(pic.art.colors[turn.side.index()].map(f64::from));
        let fall_at = |p: f64| {
            let d = Draw { pic: &pic, p, view };
            let fall = specials::falls(&d, k).into_iter().find(|fall| fall.to == on)?;
            Some((fall.look, fall.seen(&d)))
        };
        let at = |u: f64| {
            let p = turn.t_one - (1.0 - u) * falls_for;
            let (look, seen) = fall_at(p).unwrap_or_else(|| panic!("{} {form:?}: nothing falls at {u}", name(m)));
            assert_eq!(seen.0, c, "{} {form:?} at {u}", name(m));
            let paper = PAPER as f32;
            let glyph = falling_glyph(paper, look, seen, p, col);
            let arr = sight_on(&pic, k, p, view, paper);
            let shade: Vec<(f64, f64, f64)> = ring_px(c, 0.0, 50.0)
                .map(|(x, y)| (x, y, luma_f(&glyph, x, y) - luma_f(&arr, x, y)))
                .map(|(x, y, dark)| (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1, dark))
                .filter(|&(_, _, dark)| dark >= 6.0)
                .collect();
            assert!(shade.len() >= 100, "{} {form:?} at {u}: no shadow", name(m));
            let n = shade.len() as f64;
            let (x, y) = shade.iter().fold((0.0, 0.0), |s, v| (s.0 + v.0 / n, s.1 + v.1 / n));
            let darkest = shade.iter().map(|v| v.2).fold(0.0, f64::max);
            (seen.1, dmath::hypot(x, y), darkest)
        };
        let [high, near, low] = [0.5, 0.75, 0.95].map(at);
        for (a, b) in [(high, near), (near, low)] {
            assert!(
                b.0 < a.0 && b.1 <= a.1 - 3.0 && b.2 >= a.2 + 8.0,
                "{} {form:?}: (size, shadow's way off, its darkest) {a:?}, then {b:?}",
                name(m)
            );
        }
        let own = pic.scene.looks[turn.side.index()].size;
        let lands = if form == Form::Crash { BALL_R } else { own };
        let (_, (_, last)) = fall_at(turn.t_one - 1e-9).expect("the last instant");
        assert!(
            (last - head_px(lands, 0.66)).abs() < 1e-3,
            "{form:?} lands {last:.2} px big"
        );
        assert_eq!(
            fall_at(turn.t_one),
            None,
            "{} {form:?}: still there on its hit",
            name(m)
        );
    }
}

#[test]
fn a_falling_shot_is_drawn_over_its_balls_dome() {
    // seen from above, a shot coming down is nearer than the glass dome of the ball it lands on, which stands whole
    // until the hit breaks it: the sample's first every ball and its first crash onto a ball, that ball under a dome
    // from the aim on, all that is drawn over the balls ([`World::over_world`]) on paper, through a view at z 0.66 on
    // the ball. At a half, three quarters and nineteen twentieths of its fall the dome shows inside the shot's body
    // (where its glyph hides nine tenths of what lies under it) by no more than the tenth that a big shot lets through,
    // on every channel of every pixel (within a tenth of a level). And a dome is there to hide: before any shot is
    // drawn it changes 60 of those pixels or more by 20 levels
    let onto = |turn: &Turn| turn.hits.iter().any(|h| h.t == turn.t_one);
    let mut shows = Vec::new();
    for form in [Form::EveryBall, Form::Crash] {
        let (j, k) = first_special(form, onto);
        let (m, turn) = (&MATCHES[j], &MATCHES[j].turns[k]);
        let ball = (turn.hits.iter()).find(|h| h.t == turn.t_one).expect("a hit").ball;
        let view = (m.balls[ball].x, m.balls[ball].y, 0.66);
        let (bare, domed) = (wearing(m, &[]), wearing(m, &[(turn.t_aim, ball, StatusKind::Shield)]));
        let mut there = 0;
        for u in [0.5, 0.75, 0.95] {
            let p = turn.t_one - (1.0 - u) * m.clock.bar / 4.0;
            let d = Draw { pic: &bare, p, view };
            let fall = (specials::falls(&d, k).into_iter())
                .find(|fall| fall.to == (view.0, view.1))
                .expect("a fall");
            let [paper, black] = [PAPER as f32, 0.0].map(|on| falling_glyph(on, fall.look, fall.seen(&d), p, [0.0; 3]));
            let body = |i: usize| paper.data[i] - black.data[i] <= 0.1 * PAPER as f32 + 0.01;
            // how far the dome changes each channel of each pixel of what `draw` draws on paper
            let change = |draw: &dyn Fn(&World, &mut Img<f32>)| -> Vec<f32> {
                let [with, without] = [&domed, &bare].map(|pic| {
                    let mut arr = flat(PAPER as f32);
                    draw(&World::new(&Draw { pic, p, view }, None), &mut arr);
                    arr
                });
                (with.data.iter().zip(&without.data))
                    .map(|(a, b)| (a - b).abs())
                    .collect()
            };
            let under = change(&|w, arr| {
                w.d.turns().for_each(|k| sights(arr, w, k));
                balls::states(arr, w, &w.balls);
            });
            let drawn = change(&|w, arr| w.over_world(arr));
            there += (0..W * H).filter(|&i| body(3 * i) && under[3 * i] >= 20.0).count();
            let worst = (0..drawn.len())
                .filter(|&i| body(i) && drawn[i] > 0.1 * under[i] + 0.1)
                .max_by(|&a, &b| drawn[a].total_cmp(&drawn[b]));
            if let Some(i) = worst {
                shows.push(format!(
                    "{} {form:?} at {u}: by {:.0} levels, the dome before any shot by {:.0}",
                    name(m),
                    drawn[i],
                    under[i]
                ));
            }
        }
        assert!(
            there >= 60,
            "{} {form:?}: the shot hides {there} pixels of a dome",
            name(m)
        );
    }
    assert!(
        shows.is_empty(),
        "the dome shows inside the shot:\n{}",
        shows.join("\n")
    );
}

#[test]
fn a_fall_ends_exactly_on_its_hit() {
    // arithmetic alone, at every number of bars a match can have (24 to 44): onto each turn's one, and onto each eighth
    // after it (an every ball's later hits). The hit stop holds the picture at exactly the one: there the shot is gone,
    // whatever its share of the way rounds to; the instant before, it is all but down. It starts two eighths before,
    // not an instant sooner
    let look = shot_look("TROMBONE");
    for bars in 24..=44 {
        let clock = Clock::of_tempo(f64::from(bars) * 4.0 * 60.0 / 61.0);
        assert_eq!(clock.bars, bars);
        let eighth = clock.bar / 8.0;
        for (n, q) in (1..=clock.max_turns()).flat_map(|n| (0..8).map(move |q| (n, q))) {
            let t1 = clock.eighth(n, q);
            let u = |p: f64| Fall::at(p, t1, eighth, (0.0, 0.0), look, (1.0, 2.0)).map(|fall| fall.u);
            let t0 = t1 - 2.0 * eighth;
            assert_eq!(
                u(t1),
                None,
                "{bars} bars, turn {n}, eighth {q}: still falling on its hit"
            );
            assert!(u(t1.next_down()).is_some_and(|u| (0.999..=1.0).contains(&u)));
            assert_eq!((u(t0), u(t0.next_down())), (Some(0.0), None));
        }
    }
}

#[test]
fn a_covers_fog_hides_what_it_lies_on() {
    // the sample's first cover, a beat before its one (while the follow cam still has the wall) and an eighth after it,
    // through a view a pixel a unit on its first wall, its sight alone: over the wall's middle (10 units round) at most
    // half of the step from black to white under it is left, and it is pale (its luma on black 60 or more); and none of
    // it lies there as the turn aims, or from half a bar after the one
    let (j, k) = first_special(Form::Cover, |turn| !turn.writes.is_empty());
    let pic = picture_in(j, MOOD);
    let m = pic.record();
    let turn = &m.turns[k];
    let wall = &turn.writes[0].piece;
    let view = (wall.x, wall.y, 1.0);
    let c = to_screen(view, wall.x, wall.y);
    let at = |p: f64, on: f32| {
        let arr = sight_on(&pic, k, p, view, on);
        mean(
            &ring_px(c, 0.0, 10.0)
                .map(|(x, y)| luma_f(&arr, x, y))
                .collect::<Vec<_>>(),
        )
    };
    for p in [turn.t_one - m.clock.bar / 4.0, turn.t_one + m.clock.bar / 8.0] {
        let (black, white) = (at(p, 0.0), at(p, 255.0));
        assert!(
            black >= 60.0 && white - black <= 0.5 * 255.0,
            "{} at {p:.3} (its one at {:.3}): {black:.1} on black, {white:.1} on white",
            name(m),
            turn.t_one
        );
    }
    for p in [turn.t_aim, turn.t_one + m.clock.bar / 2.0] {
        let none = sight_on(&pic, k, p, view, 0.0);
        assert!(none.data.iter().all(|&v| v == 0.0), "{}: fog at {p:.3}", name(m));
    }
}

/// The first shield of the sample that domes a ball: its picture, its turn and that ball.
fn first_shield() -> (BarPicture, usize, usize) {
    let dome = |turn: &Turn| {
        (turn.status.iter())
            .find(|st| st.what == StatusKind::Shield)
            .map(|st| st.ball)
    };
    let (j, k) = first_special(Form::Shield, |turn| dome(turn).is_some());
    let ball = dome(&MATCHES[j].turns[k]).expect("a dome");
    (picture_in(j, MOOD), k, ball)
}

#[test]
fn a_shields_domes_go_up_through_the_aim_bar() {
    // the sample's first shield, its sight alone on paper, through a view a pixel a unit on a ball it domes: as it aims
    // nothing stands; a beat and a half after, half way up, its dome stands round the ball's foot and not yet over its
    // top (of the dome's rim, 1.15 to 1.3 radii out, 0.8 or more of the lowest quarter differs from the paper by 8
    // levels, and 0.05 or less of the highest); from three beats after it stands all round; and it is then the very
    // dome the ball wears from the one on (within a level on every pixel), so nothing blinks there
    let (pic, k, ball) = first_shield();
    let m = pic.record();
    let (turn, beat) = (&m.turns[k], m.clock.bar / 4.0);
    let view = (m.balls[ball].x, m.balls[ball].y, 1.0);
    let (c, r) = (to_screen(view, view.0, view.1), drawn_r(1.0));
    let quarter = |arr: &Img<f32>, down: f64| {
        let rim: Vec<bool> = ring_px(c, 1.15 * r, 1.3 * r)
            .filter(|&(x, y)| (y as f64 + 0.5 - c.1) * down > (x as f64 + 0.5 - c.0).abs())
            .map(|(x, y)| (luma_f(arr, x, y) - PAPER).abs() >= 8.0)
            .collect();
        rim.iter().filter(|&&v| v).count() as f64 / rim.len() as f64
    };
    let at = |p: f64| sight_on(&pic, k, p, view, PAPER as f32);
    let aims = at(turn.t_aim);
    assert!(aims.data.iter().all(|&v| v == PAPER as f32), "a dome as it aims");
    let half = at(turn.t_aim + 1.5 * beat);
    let (foot, top) = (quarter(&half, 1.0), quarter(&half, -1.0));
    assert!(
        foot >= 0.8 && top <= 0.05,
        "half way up {foot:.2} of its foot stands, {top:.2} of its top"
    );
    for p in [turn.t_aim + 3.0 * beat, turn.t_one - 1e-3] {
        let whole = at(p);
        let (foot, top) = (quarter(&whole, 1.0), quarter(&whole, -1.0));
        assert!(
            foot >= 0.8 && top >= 0.8,
            "at {p:.3} {foot:.2} of its foot stands, {top:.2} of its top"
        );
    }
    let (before, worn) = (at(turn.t_one - 1e-3), worn_on(&pic, turn.t_one, view, PAPER as f32));
    let jump = (ring_px(c, 0.0, 1.4 * r))
        .map(|(x, y)| (luma_f(&before, x, y) - luma_f(&worn, x, y)).abs())
        .fold(0.0, f64::max);
    assert!(jump <= 1.0, "the dome jumps {jump:.1} levels on the one");
}

#[test]
fn a_shield_and_a_cover_show_in_the_follow_cams_frame() {
    // the sample's shields (each that domes a ball) and covers, their sights alone on paper through the follow cam's
    // own view: from the one on it has gone with the shot, so what they bring their own side is there to see before it
    // goes: two beats after the aim each changes 500 pixels or more of its frame by 8 levels
    let mut unseen = Vec::new();
    let mut n = 0;
    for m in MATCHES.iter() {
        let turns: Vec<usize> = (0..m.turns.len())
            .filter(|&k| match form_of(&m.turns[k]) {
                Some(Form::Shield) => m.turns[k].status.iter().any(|st| st.what == StatusKind::Shield),
                form => form == Some(Form::Cover),
            })
            .collect();
        if turns.is_empty() {
            continue;
        }
        let pic = picture_of(Arc::new(m.clone()), art(30));
        for k in turns {
            let t = m.turns[k].t_aim + m.clock.bar / 2.0;
            let arr = sight_on(&pic, k, t, pic.camera(t), PAPER as f32);
            let changed = (0..W * H)
                .filter(|i| (luma_f(&arr, i % W, i / W) - PAPER).abs() >= 8.0)
                .count();
            n += 1;
            if changed < 500 {
                unseen.push(format!("{} turn {}: {changed}", name(m), m.turns[k].n));
            }
        }
    }
    assert!(
        n >= 20 && unseen.is_empty(),
        "{} of {n} unseen: {unseen:?}",
        unseen.len()
    );
}

/// The share of the pixels lit in either mask that are lit in both.
fn iou(a: &[bool], b: &[bool]) -> f64 {
    let both = a.iter().zip(b).filter(|&(x, y)| *x && *y).count();
    let either = a.iter().zip(b).filter(|&(x, y)| *x || *y).count();
    both as f64 / either.max(1) as f64
}

/// How much of the glyph that `alone` lights (a channel over 60) is flat white in `arr` (every channel 250 or more), 0
/// to 1.
fn white_share(arr: &Img<f32>, alone: &Img<f32>) -> f64 {
    let own: Vec<_> = (0..W * H)
        .map(|i| (i % W, i / W))
        .filter(|&(x, y)| alone.px(x, y).iter().any(|&v| v > 60.0))
        .collect();
    let white = (own.iter()).filter(|&&(x, y)| arr.px(x, y).iter().all(|&v| v >= 250.0));
    white.count() as f64 / own.len().max(1) as f64
}

#[test]
fn a_big_shot_keeps_its_colour() {
    // light added to bright paper soon turns white, and a big shot is a lot of light: added as a shot's usually is, 60
    // to 95% of each fighter's shot at a crash's size would be flat white on paper. Falling, as big as a crash's lands
    // (22 page units at a wide zoom) and as it starts (36), at most 35% of any is; and so with the sample's first giant
    // in flight. BARI SAX's, a plain disc, still is white in its middle (a fifth of its size round), and toward its rim
    // (0.75 to 0.92 of it) at least half as saturated as its side's colour
    let pic = picture_of(trumpet_tuba(), art(30));
    let mid = (W as f64 / 2.0, H as f64 / 2.0);
    let paper = PAPER as f32;
    for side in [Side::A, Side::B] {
        let col = lifted(pic.art.colors[side.index()].map(f64::from));
        for size in [22.0, 36.0].map(|size| head_px(size, 0.66)) {
            let drawn = |on: f32, fighter: &str| falling_glyph(on, shot_look(fighter), (mid, size), 1.0, col);
            for kit in KITS.iter() {
                let white = white_share(&drawn(paper, kit.fighter), &drawn(0.0, kit.fighter));
                assert!(
                    white <= 0.35,
                    "{} {size:.1} px big: {white:.2} of it white",
                    kit.fighter
                );
            }
            let ball = drawn(paper, "BARI SAX");
            let round = |lo: f64, hi: f64| -> [f64; 3] {
                let px: Vec<_> = ring_px(mid, lo * size, hi * size).collect();
                let n = px.len() as f64;
                let sum = |c: usize| {
                    px.iter()
                        .map(|&(x, y)| f64::from(ball.px(x, y)[c]).min(255.0))
                        .sum::<f64>()
                };
                std::array::from_fn(|c| sum(c) / n)
            };
            let saturation = |c: [f64; 3]| 1.0 - c[0].min(c[1]).min(c[2]) / c[0].max(c[1]).max(c[2]);
            let (core, rim) = (round(0.0, 0.2), round(0.75, 0.92));
            assert!(
                core.iter().all(|&v| v >= 245.0),
                "{side:?} {size:.1} px big: its middle {core:.0?}"
            );
            assert!(
                saturation(rim) >= 0.5 * saturation(col),
                "{side:?} {size:.1} px big: {rim:.0?} toward its rim, its side's colour {col:.0?}"
            );
        }
    }
    let (j, k) = first_special(Form::Giant, |turn| !turn.traces.is_empty());
    let pic = picture_in(j, MOOD);
    let (m, turn) = (pic.record(), &pic.record().turns[k]);
    let look = shot_look(&m.names[turn.side.index()]);
    let p = turn.t_one - m.clock.bar / 32.0;
    let (at, way) = {
        let head = |p: f64| shot_pos(&turn.traces[0], turn.t_one, m.clock.bar, p).expect("in flight");
        let (now, before) = (head(p), head(p - 0.02));
        (now, dmath::atan2(now[1] - before[1], now[0] - before[0]))
    };
    let d = Draw {
        pic: &pic,
        p,
        view: (at[0], at[1], 0.66),
    };
    let mut on = flat(paper);
    fly(&mut on, &d, k, &Struck::default());
    let mut alone = flat(0.0);
    let pose = Pose::of_shot(look, mid, head_px(3.0 * look.size, 0.66), way, p);
    light_posed(&mut alone, look.glyph, pose, [255.0; 3], 1.0);
    let white = white_share(&on, &alone);
    assert!(white <= 0.35, "{}'s giant: {white:.2} of it white", name(m));
}

#[test]
fn a_shot_at_its_usual_size_is_light_alone() {
    // TRUMPET's and TUBA's shots in flight, a pixel a unit: what each adds to paper is what it adds to black, on every
    // pixel (within a thousandth of a level), as every shot at the size its fighter shoots it always did: only a big
    // one hides what lies under it
    let m = trumpet_tuba();
    let pic = picture_of(m.clone(), art(30));
    for side in [Side::A, Side::B] {
        let (k, p, head, _) = mid_flight(&m, side);
        let view = (head.0, head.1, 1.0);
        let black = shot_light(&pic, k, p, view);
        let mut paper = flat(PAPER as f32);
        fly(&mut paper, &Draw { pic: &pic, p, view }, k, &Struck::default());
        let off = (paper.data.iter().zip(&black.data))
            .map(|(on, off)| (on - PAPER as f32 - off).abs())
            .fold(0.0, f32::max);
        assert!(lit_px(&black) > 100 && off < 1e-3, "{side:?}: {off} levels apart");
    }
}

/// How much of the light `light` reads as the glyph that `alone` holds, whose middle and size on the screen are `at`:
/// within 1.3 of its size of its middle, the share of the pixels lit in either (a channel over 60) that are lit in
/// both.
fn reads_as(light: &Img<f32>, alone: &Img<f32>, (c, size): ((f64, f64), f64)) -> f64 {
    let on = |a: &Img<f32>| -> Vec<bool> {
        ring_px(c, 0.0, 1.3 * size)
            .map(|(x, y)| a.px(x, y).iter().any(|&v| v > 60.0))
            .collect()
    };
    iou(&on(light), &on(alone))
}

#[test]
fn each_shot_reads_at_wide_zooms() {
    // carried ruling R77, mid-flight through a view at z 0.66 on the head (the follow cam's usual zooms run 0.5 to
    // 0.9): TRUMPET's eighth and TUBA's bell are drawn as big as at shots::HEAD_Z at the least, and clear of their
    // trails: within 1.3 of that size of the head, the pixels the shot's light lights (a channel over 60) are those its
    // glyph alone lights there (IoU >= 0.75); and the two heads light different shapes round them (IoU < 0.8). A
    // special's own shots stand clearer still (IoU >= 0.9): the sample's first beam's head, once it is 150 units from
    // the ball it left (0.93; 0.88 if its trail ran on under it, 0.78 if it did not thin before it), and what its first
    // crash drops, four fifths down (all of it)
    let m = trumpet_tuba();
    let pic = picture_of(m.clone(), art(30));
    let z: f64 = 0.66;
    let mid = (W as f64 / 2.0, H as f64 / 2.0);
    let colour = |pic: &BarPicture, side: Side| lifted(pic.art.colors[side.index()].map(f64::from));
    let alone = |look: ShotLook, heading: f64, p: f64, col: [f64; 3]| {
        let size = look.size * z.max(HEAD_Z);
        let mut alone: Img<f32> = Img::new(W, H, 3);
        let pose = Pose::of_shot(look, mid, size, heading, p);
        light_posed(&mut alone, look.glyph, pose, col, 1.0);
        (alone, size)
    };
    let reads = |who: &str, least: f64, light: &Img<f32>, (alone, size): (Img<f32>, f64)| {
        let lit = lit_px(&alone);
        assert!(lit > 60, "{who}: its glyph alone lights {lit} pixels");
        let clear = reads_as(light, &alone, (mid, size));
        assert!(
            clear >= least,
            "{who} at z {z}: its light and its glyph's alone {size:.1} px big share {clear:.2} of them"
        );
    };
    let masks = [Side::A, Side::B].map(|side| {
        let (k, p, head, dir) = mid_flight(&m, side);
        let look = shot_look(&m.names[side.index()]);
        let light = shot_light(&pic, k, p, (head.0, head.1, z));
        let heading = dmath::atan2(dir.1, dir.0);
        reads(
            &m.names[side.index()],
            0.75,
            &light,
            alone(look, heading, p, colour(&pic, side)),
        );
        head_mask(&light, mid, dir)
    });
    let both = iou(&masks[0], &masks[1]);
    assert!(
        both < 0.8,
        "at z {z} TRUMPET's and TUBA's heads light {both:.2} of the same pixels"
    );

    let (j, k) = first_special(Form::Beam, |turn| !turn.traces.is_empty());
    let pic = picture_in(j, MOOD);
    let (m, turn) = (pic.record(), &pic.record().turns[k]);
    let (p, to, way) = (0_u32..)
        .map(|f| turn.t_aim + f64::from(f) / 60.0)
        .take_while(|&p| p < turn.t_end)
        .find_map(|p| {
            let view = WHOLE;
            let (from, to, _) = specials::beam_now(&Draw { pic: &pic, p, view }, k)?;
            let way = (to[0] - from[0], to[1] - from[1]);
            (dmath::hypot(way.0, way.1) >= 150.0).then_some((p, to, way))
        })
        .expect("a beam 150 units long");
    let light = sight_on(&pic, k, p, (to[0], to[1], z), 0.0);
    let look = shot_look(&m.names[turn.side.index()]);
    let head = alone(look, dmath::atan2(way.1, way.0), p, colour(&pic, turn.side));
    reads(&format!("{}'s beam", name(m)), 0.9, &light, head);

    let (j, k) = first_special(Form::Crash, |_| true);
    let pic = picture_in(j, MOOD);
    let (m, turn) = (pic.record(), &pic.record().turns[k]);
    let p = turn.t_one - 0.2 * m.clock.bar / 4.0;
    let on = |view: (f64, f64, f64)| Draw { pic: &pic, p, view };
    let fall = specials::falls(&on(WHOLE), k).pop().expect("a fall");
    let d = on((fall.to.0, fall.to.1, z));
    let light = sight_on(&pic, k, p, d.view, 0.0);
    let head = falling_glyph(0.0, fall.look, fall.seen(&d), p, colour(&pic, turn.side));
    reads(&format!("{}'s crash", name(m)), 0.9, &light, (head, fall.seen(&d).1));
}

// A shatter at every pop, and the K.O. (Task V10).

/// The sample's first match of one ball a side that `loser` loses: its picture, the page point its popped ball stood on
/// and when it popped (the K.O.). The only glass on its page is that ball's.
fn one_pop(loser: Side) -> (BarPicture, (f64, f64), f64) {
    (MATCHES.iter().filter(|m| m.balls.len() == 2))
        .find_map(|m| {
            let (b, t) = (m.balls.iter().zip(pops(m))).find_map(|(b, pop)| Some((b, pop?)))?;
            (b.side == loser).then(|| (picture_of(Arc::new(m.clone()), art(30)), (b.x, b.y), t))
        })
        .expect("a match one ball a side with a K.O.")
}

/// Paper lit by the desk lamp, flat, without the page's grain.
const LIT_PAPER: [f64; 3] = [214.0, 205.0, 184.0];

/// The popped balls' glass alone at the picture time `p` through `view`, on flat [`LIT_PAPER`] ([`glass_on`]).
fn glass_on_paper(pic: &BarPicture, p: f64, view: (f64, f64, f64)) -> Img<f32> {
    glass_on(LIT_PAPER, &World::new(&Draw { pic, p, view }, None))
}

/// The popped balls' glass alone in the world `w`, on a flat page of the colour `under`: what of it lies under the
/// balls, then what flies over them and a ball cracked but still whole.
fn glass_on(under: [f64; 3], w: &World) -> Img<f32> {
    let mut arr = Img::from_vec(W, H, 3, under.map(|c| c as f32).repeat(W * H));
    shatter::lying(&mut arr, w);
    shatter::flying(&mut arr, w);
    shatter::cracked(&mut arr, w);
    arr
}

/// The pixels of `arr` that differ from flat [`LIT_PAPER`] by more than 4 levels in a channel.
fn off_paper(arr: &Img<f32>) -> Vec<(usize, usize)> {
    (0..H)
        .flat_map(|y| (0..W).map(move |x| (x, y)))
        .filter(|&(x, y)| (arr.px(x, y).iter().zip(LIT_PAPER)).any(|(&v, c)| (f64::from(v) - c).abs() > 4.0))
        .collect()
}

#[test]
fn every_pop_shatters() {
    // every popped ball of the sample is in the frame's shatters from its pop's time on, at the seconds since as its
    // shard time, and not an instant before; a ball that stood to the end has none; and its shards lie inside the page
    // at shard time 7 s, as far as the kit flies them
    let mut popped = 0;
    for m in MATCHES.iter() {
        let pic = picture_of(Arc::new(m.clone()), art(30));
        for (ball, pop) in pops(m).into_iter().enumerate() {
            let own = (pic.scene.shatters.iter()).find(|(i, ..)| *i == ball);
            let Some(t) = pop else {
                assert!(own.is_none(), "{}: ball {ball} never popped", name(m));
                continue;
            };
            let (_, at, own) = own.unwrap_or_else(|| panic!("{}: ball {ball} has no shatter", name(m)));
            assert_eq!(*at, t, "{}: ball {ball}", name(m));
            let now = |p: f64| {
                let d = Draw {
                    pic: &pic,
                    p,
                    view: WHOLE,
                };
                (shatters(&d).filter(|(i, ..)| *i == ball))
                    .map(|(_, since, flight)| (since, std::ptr::eq(flight, own)))
                    .collect::<Vec<_>>()
            };
            assert_eq!(now(t - 1e-9), [], "{}: ball {ball} before its pop", name(m));
            for after in [0.0, 0.3, 7.5] {
                assert_eq!(
                    now(t + after),
                    [(t + after - t, true)],
                    "{}: ball {ball}, {after} s after its pop",
                    name(m)
                );
            }
            let shards = own.parts_at(7.0);
            assert!(!shards.is_empty(), "{}: ball {ball} has no shards", name(m));
            for s in shards {
                assert!(
                    (0.0..=PAGE_W).contains(&s.at.0) && (0.0..=PAGE_H).contains(&s.at.1),
                    "{}: ball {ball}'s shard {s:?} off the page",
                    name(m)
                );
            }
            popped += 1;
        }
    }
    assert!(popped > 100, "{popped} balls popped in the sample");
}

#[test]
fn a_ball_breaks_where_it_stood_and_its_glass_stays() {
    // a popped ball's glass alone on flat paper, through a view at z 0.66 on it. At its pop (which the hit stop may hold
    // for a sixteenth) it is the ball cracked where it stood: 0.9 or more of the ball as it was drawn is glass, and none
    // of it nor its shadow lies beyond 2 drawn radii. 0.3 s later it has burst: 30 pixels or more of it beyond 2 radii,
    // some of it over the balls standing by (flying), and the ball's place all but open again (under 0.6 of it glass).
    // From 3 s after the pop it lies still, all of it under the balls, as it does to the end
    for loser in [Side::A, Side::B] {
        let (pic, at, t) = one_pop(loser);
        let view = (at.0, at.1, 0.66);
        let (c, r) = (to_screen(view, at.0, at.1), drawn_r(0.66));
        let far = |(x, y): (usize, usize)| dmath::hypot(x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1) / r;
        let glass = |age: f64| off_paper(&glass_on_paper(&pic, t + age, view));
        let filled = |px: &[(usize, usize)]| {
            let within = |v: &[(usize, usize)]| v.iter().filter(|&&q| far(q) <= 0.9).count() as f64;
            within(px) / within(&(0..H).flat_map(|y| (0..W).map(move |x| (x, y))).collect::<Vec<_>>())
        };
        let (cracked, burst) = (glass(0.0), glass(0.3));
        assert!(
            filled(&cracked) >= 0.9,
            "{loser:?}: {:.2} of the ball is glass at its pop",
            filled(&cracked)
        );
        assert!(
            cracked.iter().all(|&q| far(q) <= 2.0),
            "{loser:?}: glass far from the ball at its pop"
        );
        let out = burst.iter().filter(|&&q| far(q) > 2.0).count();
        assert!(out >= 30, "{loser:?}: {out} pixels of glass beyond 2 radii 0.3 s on");
        assert!(
            filled(&burst) < 0.6,
            "{loser:?}: {:.2} of the ball is glass 0.3 s on",
            filled(&burst)
        );
        let over = |age: f64| {
            let d = Draw {
                pic: &pic,
                p: t + age,
                view,
            };
            let mut arr = flat(0.0);
            arr.data.fill(PAPER as f32);
            shatter::flying(&mut arr, &World::new(&d, None));
            arr.data.iter().filter(|&&v| v != PAPER as f32).count()
        };
        assert!(
            over(0.3) > 0 && over(3.0) == 0,
            "{loser:?}: {} then {}",
            over(0.3),
            over(3.0)
        );
        let still = glass_on_paper(&pic, t + 3.0, view);
        assert!(!off_paper(&still).is_empty(), "{loser:?}: no glass left 3 s on");
        for age in [4.5, 9.0] {
            assert!(
                glass_on_paper(&pic, t + age, view).data == still.data,
                "{loser:?}: the glass moved between 3 and {age} s after the pop"
            );
        }
    }
}

#[test]
fn a_lights_out_dims_the_glass() {
    // a lights-out while the glass of a ball popped three seconds or more before lies on the page, through a view at z
    // 0.66 on that ball's spot: just before the turn aims the glass has edges 15 levels or more brighter than the lit
    // paper it lies on, at its full dark (World::dim 1) none brighter than it by a level; and the light the glass gives
    // of its own, on black, is then under 0.4 of what it was
    let (m, k, ball) = (MATCHES.iter())
        .find_map(|m| {
            (m.turns.iter().enumerate())
                .filter(|(_, turn)| trick_of(m, turn) == Some(Trick::LightsOut))
                .find_map(|(k, turn)| {
                    let ball = pops(m)
                        .iter()
                        .position(|pop| pop.is_some_and(|t| t + 3.0 < turn.t_aim))?;
                    Some((m, k, ball))
                })
        })
        .expect("a lights-out over a page with glass on it");
    let pic = picture_of(Arc::new(m.clone()), art(30));
    let (turn, b) = (&m.turns[k], &m.balls[ball]);
    let at = |p: f64| {
        let d = Draw {
            pic: &pic,
            p,
            view: (b.x, b.y, 0.66),
        };
        let w = World::new(&d, None);
        let on = |under: [f64; 3]| -> Vec<f64> {
            let arr = glass_on(under, &w);
            arr.data
                .chunks(3)
                .map(|c| luma(&[0, 1, 2].map(|k| c[k].clamp(0.0, 255.0) as u8)))
                .collect()
        };
        let paper = luma(&LIT_PAPER.map(|c| c as u8));
        let up = on(LIT_PAPER).into_iter().fold(f64::MIN, |up, v| up.max(v - paper));
        (w.dim, up, on([0.0; 3]).iter().sum::<f64>())
    };
    let (before, dark) = (at(turn.t_aim - 1e-3), at(turn.t_aim + 3.5 * m.clock.bar / 4.0));
    let what = name(m);
    assert_eq!(
        (before.0, dark.0),
        (0.0, 1.0),
        "{what}: how dark it is before, and in the dark"
    );
    assert!(
        before.1 >= 15.0 && dark.1 < 1.0,
        "{what}: the glass's edges {:.1} levels over the paper before, {:.1} in the dark",
        before.1,
        dark.1
    );
    assert!(
        dark.2 < 0.4 * before.2 && dark.2 > 0.0,
        "{what}: the glass's own light {:.0} before, {:.0} in the dark",
        before.2,
        dark.2
    );
}

#[test]
fn the_cards_cover_the_glass() {
    // a match with a K.O. and more balls popped, with its glass and without it (its shatters taken out): the frames
    // differ while the page shows, but not in the winner card's panel once the card is whole, and not at all from when
    // the line-up card's sheet is whole again to the last frame, so the video loops with no glass on or through the card
    let k = (MATCHES.iter())
        .position(|m| m.t_ko.is_some() && pops(m).iter().flatten().count() >= 3)
        .expect("a match with three pops and a K.O.");
    let with = picture_in(k, MOOD);
    let mut without = picture_in(k, MOOD);
    without.scene.shatters.clear();
    let m = with.record();
    let differ = |t: f64, zone: [usize; 4]| {
        let (a, b) = (with.at(t).0, without.at(t).0);
        let [x0, y0, x1, y1] = zone;
        (y0..y1)
            .flat_map(|y| (x0..x1).map(move |x| (x, y)))
            .filter(|&(x, y)| a.px(x, y) != b.px(x, y))
            .count()
    };
    let all = [0, 0, W, H];
    let t_ko = m.t_ko.expect("a K.O.");
    assert!(differ(t_ko + 0.3, all) > 100, "{}: no glass at the K.O.", name(m));
    let times = &with.screen.times;
    let (from, until) = times.winner.expect("a winner card");
    let whole = (from + until) / 2.0;
    assert_eq!(times.winner_card(whole), 1.0);
    let (_, log) = with.at(whole);
    let panel = (log.boxes.iter())
        .find(|b| b.info == "winner card")
        .map(|b| [b.x0, b.y0, b.x1, b.y1].map(|v| v as usize))
        .expect("the winner card's panel");
    assert_eq!(differ(whole, panel), 0, "{}: glass on the winner card", name(m));
    let end = (with.nf() - 1) as f64 / f64::from(with.fps());
    let back = (0..with.nf())
        .map(|f| f as f64 / f64::from(with.fps()))
        .find(|&t| t > times.leaves && times.sheet(t) >= 1.0)
        .expect("the card comes back");
    for t in [back, (back + end) / 2.0, end] {
        assert_eq!(
            differ(t, all),
            0,
            "{}: glass through the line-up card at {t:.3} s",
            name(m)
        );
    }
}

/// How much brighter the K.O. of `pic`'s match makes the screen from one frame to the next over its first second, from
/// two frames before it on (its first an even frame at 60 fps, so that every other one is a frame at 30 fps): at 60 fps
/// and at 30, the biggest step of the mean luma and when after the K.O. it comes, and the biggest share of the screen's
/// pixels that brighten by 20 levels or more at once. Unless `every` frame is wanted, only those of the first third of
/// the second are drawn at 60 fps, in which the light breaks out and the camera punches in; then it only fades.
fn ko_steps(pic: &BarPicture, every: bool) -> [(u32, f64, f64, f64); 2] {
    let t_ko = pic.record().t_ko.expect("a K.O.");
    let first = (t_ko * 60.0).ceil() as usize / 2 * 2;
    // each frame once
    let frames: BTreeMap<usize, (f64, Rgb8)> = (first - 2..=first + 60)
        .filter(|f| every || *f <= first + 20 || f % 2 == 0)
        .map(|f| (f, pic.at(f as f64 / 60.0).0))
        .map(|(f, img)| (f, (mean_luma(&img), img)))
        .collect();
    [(60, 1), (30, 2)].map(|(fps, on)| {
        let (mut step, mut at, mut share) = (0.0, 0.0, 0.0_f64);
        for (f, (now, img)) in frames.iter().filter(|(f, _)| *f % on == 0) {
            let Some((before, was)) = frames.get(&(f - on)) else {
                continue;
            };
            if (now - before).abs() > step {
                (step, at) = ((now - before).abs(), *f as f64 / 60.0 - t_ko);
            }
            let up = (was.data.chunks(3).zip(img.data.chunks(3)))
                .filter(|(a, b)| luma(b) - luma(a) >= 20.0)
                .count();
            share = share.max(up as f64 / (W * H) as f64);
        }
        (fps, step, at, share)
    })
}

/// The K.O.s of the sample whose light comes closest to a flash (`no_ko_of_the_sample_flashes` tells): the first two
/// now, the first two while its light broke out harder, and the first by a crash, whose own light adds to it.
const BRIGHTEST: [(&str, &str); 4] = [
    ("OCTOBASS", "ACCORDION"),
    ("ELECTRIC", "BARI SAX"),
    ("TENOR SAX", "CONTRABASS"),
    ("BASS DRUM", "MELLOPHONE"),
];

#[test]
fn the_ko_lights_the_page_without_a_flash() {
    // over the first second of the sample's brightest K.O.s, at 30 and 60 fps: under 25 % of the screen's pixels
    // brighten by 20 levels or more from one frame to the next, and consecutive frames' mean luma differ by at most 8.
    // Through the view of 0.1 s after it, the page within 40 units of the popped ball is 15 levels or more brighter then
    // than a second after it. Its light (an emitter reaching 80 units over the ball) is there at the K.O., breaks out
    // brighter once the ball has cracked and is out by 0.8 s after it. Its white glow round the ball is not there at
    // the K.O., while the picture may be held on the cracked ball; it is there, as wide as the ball at the least, as
    // the glass flies, and out by 0.7 s after the K.O. No other pop has either
    for (a, b) in BRIGHTEST {
        let m = (MATCHES.iter()).find(|m| m.names[0] == a && m.names[1] == b).expect(a);
        let pic = picture_of(Arc::new(m.clone()), art(60));
        for (fps, step, at, share) in ko_steps(&pic, false) {
            assert!(
                share < 0.25 && step <= 8.0,
                "{} at {fps} fps: the mean luma moves {step:.2} levels {at:.3} s after the K.O., {share:.3} of the \
                 screen brightens at once",
                name(m)
            );
        }
        let t_ko = m.t_ko.expect("a K.O.");
        let mut hits = m.turns.iter().flat_map(|turn| &turn.hits);
        let popped = hits.rfind(|h| h.popped && h.t == t_ko);
        let ball = &m.balls[popped.expect("the ball the K.O. popped").ball];
        let (x, y) = (ball.x, ball.y);
        let view = pic.camera(t_ko + 0.1);
        let c = to_screen(view, x, y);
        let round = |after: f64| {
            let (img, _) = pic.draw(picture_time(m, t_ko + after), view);
            let px: Vec<f64> = ring_px(c, 0.0, 40.0 * view.2)
                .map(|(x, y)| luma(img.px(x, y)))
                .collect();
            assert!(px.len() > 500, "{}: {} pixels round the popped ball", name(m), px.len());
            mean(&px)
        };
        let (at, later) = (round(0.1), round(1.0));
        assert!(
            at >= later + 15.0,
            "{}: the page round the popped ball {at:.1} 0.1 s after the K.O., {later:.1} a second after",
            name(m)
        );
        // the K.O.'s light and its glow in the world at the picture's time `p`: no other light of the page reaches 80
        // units, and no other glow round the ball is as wide as it and near white
        let lit = |p: f64| {
            let d = Draw { pic: &pic, p, view };
            let w = World::new(&d, None);
            let mut glows = Vec::new();
            w.glows(&mut glows);
            glows.retain(|g| {
                let (low, top) = (
                    g.col[0].min(g.col[1]).min(g.col[2]),
                    g.col[0].max(g.col[1]).max(g.col[2]),
                );
                dmath::hypot(g.x - c.0, g.y - c.1) < 1e-6 && g.r >= drawn_r(view.2) && low >= 0.8 * top && top >= 250.0
            });
            let light: Vec<Emitter> = w.emitters.iter().filter(|e| e.r == 80.0).copied().collect();
            (light, glows.iter().map(|g| g.inten).fold(0.0, f64::max))
        };
        let what = name(m);
        assert_eq!(lit(t_ko - 1e-6), (vec![], 0.0), "{what}: before the K.O.");
        let ((on, held), (out, white)) = (lit(t_ko), lit(t_ko + 0.125));
        assert!(on.len() == 1 && on[0].at == [x, y, HB], "{what}: {on:?}");
        assert!(
            out.len() == 1 && out[0].at == on[0].at && out[0].rgb[0] > on[0].rgb[0],
            "{what}: {on:?} at the K.O., {out:?} as the glass flies"
        );
        assert!(
            held == 0.0 && white >= 0.5,
            "{what}: a white glow of {held:.2} at the K.O., of {white:.2} as the glass flies"
        );
        assert_eq!(lit(t_ko + 0.7 + 1e-6).1, 0.0, "{what}: still glowing 0.7 s after");
        assert_eq!(lit(t_ko + 0.8 + 1e-6), (vec![], 0.0), "{what}: still lit 0.8 s after");
        for t in pops(m).into_iter().flatten().filter(|&t| t + 0.1 < t_ko) {
            assert_eq!(lit(t + 0.1), (vec![], 0.0), "{what}: a pop at {t} lit as the K.O.");
        }
    }
}

#[test]
fn the_cracked_ball_shows_while_the_ko_is_held() {
    // the picture the hit stop holds at a K.O. by a shot and at one by a crash, the beaten side in a pale side's
    // colours, a gold one's, a grey one's and a near-black one's: on every side of the cracked ball (each quarter of
    // it, out to 0.95 of its drawn radius) its cracks and edges show, a tenth or more of the pixels 25 levels or more
    // darker than that quarter's brightest
    let held = |crash: bool| {
        (MATCHES.iter())
            .find(|m| {
                let turn = m.turns.iter().find(|turn| Some(turn.n) == m.ko_turn);
                turn.is_some_and(|turn| (form_of(turn) == Some(Form::Crash)) == crash && m.t_ko == Some(turn.t_one))
                    && m.t_ko.is_some_and(|t| picture_time(m, t + 0.02) == t)
            })
            .expect("a K.O. on the one")
    };
    let sides = [
        ("HARP", [244, 228, 190], [166, 146, 104]),
        ("FLUTE", [222, 232, 246], [120, 134, 162]),
        ("TRUMPET", [255, 214, 60], [168, 124, 18]),
        ("BASS DRUM", [128, 128, 140], [64, 64, 76]),
        ("SUB-CONTRABASS SAX", [34, 32, 40], [14, 13, 18]),
    ];
    for m in [held(false), held(true)] {
        let t_ko = m.t_ko.expect("a K.O.");
        let mut hits = m.turns.iter().flat_map(|turn| &turn.hits);
        let ball = &m.balls[hits.rfind(|h| h.popped && h.t == t_ko).expect("the last ball").ball];
        for (who, color, dark) in sides {
            let mut art = art(30);
            art.colors[ball.side.index()] = color;
            art.darks[ball.side.index()] = dark;
            let pic = picture_of(Arc::new(m.clone()), art);
            let (img, view) = (pic.at(t_ko + 0.02).0, pic.camera(t_ko + 0.02));
            let c = to_screen(view, ball.x, ball.y);
            for (right, below) in [(false, false), (true, false), (false, true), (true, true)] {
                let quarter: Vec<f64> = ring_px(c, 0.0, 0.95 * drawn_r(view.2))
                    .filter(|&(x, y)| (x as f64 + 0.5 > c.0) == right && (y as f64 + 0.5 > c.1) == below)
                    .map(|(x, y)| luma(img.px(x, y)))
                    .collect();
                let bright = quarter.iter().copied().fold(0.0, f64::max);
                let dark = quarter.iter().filter(|&&v| v <= bright - 25.0).count() as f64 / quarter.len() as f64;
                assert!(
                    dark >= 0.1,
                    "{}, {who}'s ball at the K.O., right {right}, below {below}: {dark:.2} of it shows (its brightest \
                     {bright:.0})",
                    name(m)
                );
            }
        }
    }
}

/// Every K.O. of the sample, drawn: over its first second at 30 and 60 fps the mean luma moves at most 8 levels from one
/// frame to the next, and under 25 % of the screen brightens by 20 levels or more. Ignored for its time (some 60 frames
/// a K.O.). Run it by hand after a change to the K.O.'s light, the page's light or the camera's punch
/// (`-- --ignored --nocapture` lists them, the closest to a flash first), and put its first two in [`BRIGHTEST`].
#[test]
#[ignore = "draws the first second of every K.O. of the sample, some 2000 frames; the quick test draws the brightest"]
fn no_ko_of_the_sample_flashes() {
    let kos: Vec<&Match> = MATCHES.iter().filter(|m| m.t_ko.is_some()).collect();
    let steps = Mutex::new(Vec::new());
    on_every_core(kos.len(), |i| {
        let m = kos[i];
        let by = ko_steps(&picture_of(Arc::new(m.clone()), art(60)), true);
        let turn = m.turns.iter().find(|turn| Some(turn.n) == m.ko_turn);
        let form = form_of(turn.expect("the K.O.'s turn"));
        steps
            .lock()
            .expect("no K.O.'s check panicked")
            .push((name(m), form, by));
    });
    let mut steps = steps.into_inner().expect("no K.O.'s check panicked");
    let worst = |by: &[(u32, f64, f64, f64); 2]| by[0].1.max(by[1].1);
    steps.sort_by(|a, b| worst(&b.2).total_cmp(&worst(&a.2)).then_with(|| a.0.cmp(&b.0)));
    for (what, form, by) in &steps {
        let [a, b] = by.map(|(fps, step, at, share)| format!("{fps} fps {step:.2} at {at:.3} s, share {share:.3}"));
        println!("{what}, {form:?}: {a}; {b}");
    }
    assert!(steps.len() > 30, "{} K.O.s", steps.len());
    for (what, _, by) in &steps {
        assert!(worst(by) <= 8.0 && by.iter().all(|b| b.3 < 0.25), "{what}: {by:.2?}");
    }
}

#[test]
fn mic_drop_drops_a_microphone() {
    // the Voice's MIC DROP drops a microphone, not the lyric plate its shots are; every other crash of the sample drops
    // its fighter's own shot. Each a third of an eighth before it lands, through a view at z 0.9 on it, its sight alone
    // on black: three quarters or more of what it lights there are its own glyph's ([`reads_as`]), and fewer the
    // other's
    let mut mics = 0;
    for (j, m) in MATCHES.iter().enumerate() {
        for (k, turn) in m
            .turns
            .iter()
            .enumerate()
            .filter(|(_, turn)| form_of(turn) == Some(Form::Crash))
        {
            let pic = picture_in(j, MOOD);
            let p = turn.t_one - m.clock.bar / 24.0;
            let on = |view: (f64, f64, f64)| Draw { pic: &pic, p, view };
            let falls = specials::falls(&on(WHOLE), k);
            let [fall] = falls.as_slice() else {
                panic!("{}: turn {} drops {} shots", name(m), turn.n, falls.len());
            };
            let d = on((fall.to.0, fall.to.1, 0.9));
            let col = lifted(pic.art.colors[turn.side.index()].map(f64::from));
            let shot = shot_look(&m.names[turn.side.index()]);
            let mic = ShotLook {
                glyph: Glyph::Mic,
                spin: 0.0,
                ..shot
            };
            let sight = sight_on(&pic, k, p, d.view, 0.0);
            let at = fall.seen(&d);
            let [own, mic] = [shot, mic].map(|look| reads_as(&sight, &falling_glyph(0.0, look, at, p, col), at));
            let voice = m.names[turn.side.index()] == "VOICE";
            mics += usize::from(voice);
            assert!(
                if voice {
                    mic >= 0.75 && mic > own
                } else {
                    own >= 0.75 && own > mic
                },
                "{}, turn {}: it falls {own:.2} like its shot and {mic:.2} like a microphone",
                name(m),
                turn.n
            );
        }
    }
    assert!(mics > 0, "no MIC DROP in the sample");
}

// The HUD and the mini-map at Boxing's quality (Task V7).

use bf_barfight::kit::Level;

use super::hud::{self, Hud, Pill};
use super::{minimap, skin};
use crate::boxlook::text::{OUTLINE, PANEL_EDGE};
use crate::ui::{DrawLog, Kind, Noted};

/// A page of plain lit paper to draw the screen's parts on.
fn plain_page() -> Rgb8 {
    Img::filled(W, H, &[200, 180, 150])
}

/// The top bar at the video's time `t` on a plain page, with its log.
fn top_bar(pic: &BarPicture, t: f64) -> (Rgb8, DrawLog) {
    let (mut img, mut log) = (plain_page(), DrawLog::new());
    pic.screen.hud.top_bar(&mut img, &mut log, pic, t, 1.0);
    (img, log)
}

/// The mini-map at the picture's time `p` on a plain page, the camera looking through `view`.
fn map_at(pic: &BarPicture, p: f64, view: (f64, f64, f64)) -> Rgb8 {
    let mut img = plain_page();
    pic.screen.map.draw(&mut img, &mut DrawLog::new(), pic, p, view, 1.0);
    img
}

/// The pixels of `img` in the box from (`x0`, `y0`) to one short of (`x1`, `y1`).
fn in_box(img: &Rgb8, [x0, y0, x1, y1]: [i32; 4]) -> impl Iterator<Item = &[u8]> {
    (y0..y1).flat_map(move |y| (x0..x1).map(move |x| img.px(x as usize, y as usize)))
}

/// Whether the pixel `c` is within `by` of `want` in every channel.
fn near(c: &[u8], want: [f64; 3], by: f64) -> bool {
    (0..3).all(|k| (f64::from(c[k]) - want[k]).abs() <= by)
}

/// Side `s`'s balls in their order.
fn team(m: &Match, s: usize) -> Vec<usize> {
    let mut balls: Vec<usize> = (0..m.balls.len()).filter(|&i| m.balls[i].side.index() == s).collect();
    balls.sort_by_key(|&i| m.balls[i].idx);
    balls
}

/// The label `info` in the log.
fn label_in<'l>(log: &'l DrawLog, info: &str) -> &'l Noted {
    (log.boxes.iter())
        .find(|b| b.kind == Kind::Label && b.info == info)
        .unwrap_or_else(|| panic!("no {info} logged"))
}

#[test]
fn a_low_bar_runs_hot() {
    // after each turn of matches of 1 to 4 a side: the bar of a ball with a quarter of its HP or less left shows its
    // fill in LOW (within 2; however little is left, some of it shows) and none in its side's colour; a ball with more,
    // its side's colour and no LOW; a popped one no fill at all, but a light line crossing its empty well
    let (mut low, mut high, mut out) = (0, 0, 0);
    for k in [0, 1, 2, 3, 13, 14, 15] {
        let pic = picture_in(k, MOOD);
        let m = pic.record();
        for turn in &m.turns {
            let t = turn.t_end - 1e-3;
            if pic.screen.times.match_screen(t) < 1.0 || m.t_ko.is_some_and(|ko| ko <= t) {
                continue;
            }
            let (img, _) = top_bar(&pic, t);
            for s in 0..2 {
                let own = lifted(pic.art().colors[s].map(f64::from));
                let balls = team(m, s);
                for (j, &ball) in balls.iter().enumerate() {
                    let hp = turn.hp[ball] / m.balls[ball].hp0;
                    let b = hud::bar_box(s, j, balls.len());
                    let hot = in_box(&img, b).filter(|c| near(c, skin::LOW, 2.0)).count();
                    let full = in_box(&img, b).filter(|c| near(c, own, 2.0)).count();
                    let what = format!("{} after turn {}, side {s}'s ball {j} at {hp:.3}", name(m), turn.n);
                    if hp <= 0.0 {
                        let light = in_box(&img, b).filter(|c| luma(c) > 60.0 && luma(c) < 140.0).count();
                        assert!(hot == 0 && full == 0 && light >= 6, "{what}: {hot} {full} {light}");
                        out += 1;
                    } else if hp <= 0.25 {
                        assert!(hot >= 8 && full == 0, "{what}: {hot} hot, {full} its colour");
                        low += 1;
                    } else {
                        assert!(hot == 0 && full >= 8, "{what}: {hot} hot, {full} its colour");
                        high += 1;
                    }
                }
            }
        }
    }
    assert!(low >= 5 && high >= 50 && out >= 5, "{low} low, {high} high, {out} out");
}

#[test]
fn the_beat_reads_on_lit_pips() {
    // on each of a turn's eight beats, the middle of each pip (within 2.5 pixels): the beat's now is the brightest of
    // the eight by 40 levels or more, white-hot; on the one, the turn's fifth beat, it is red
    let pic = picture_in(0, MOOD);
    let turn = &pic.record().turns[1];
    let beat = (turn.t_end - turn.t_aim) / 8.0;
    for now in 0..8 {
        let mut img = plain_page();
        let t = turn.t_aim + (now as f64 + 0.5) * beat;
        pic.screen.hud.dots(&mut img, &mut DrawLog::new(), t, 1.0);
        let pips: Vec<[f64; 3]> = (0..8)
            .map(|k| {
                let (cx, cy) = (180.0 + (k as f64 - 3.5) * 13.0, 157.0);
                let (mut sum, mut n) = ([0.0; 3], 0.0);
                for y in 153..161 {
                    for x in cx as i32 - 4..cx as i32 + 5 {
                        let (dx, dy) = (f64::from(x) + 0.5 - cx, f64::from(y) + 0.5 - cy);
                        if dx * dx + dy * dy <= 2.5 * 2.5 {
                            for (s, &c) in sum.iter_mut().zip(img.px(x as usize, y as usize)) {
                                *s += f64::from(c);
                            }
                            n += 1.0;
                        }
                    }
                }
                sum.map(|s| s / n)
            })
            .collect();
        let light = |c: [f64; 3]| 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
        for (k, &pip) in pips.iter().enumerate().filter(|&(k, _)| k != now) {
            assert!(
                light(pips[now]) >= light(pip) + 40.0,
                "beat {now}: pip {k} at {pip:?} against {:?}",
                pips[now]
            );
        }
        let [r, g, b] = pips[now];
        if now == 4 {
            assert!(r > 1.5 * g && r > 1.5 * b, "the one: {:?}", pips[now]);
        } else {
            assert!(b > 0.75 * r && g > 0.85 * r, "beat {now}: {:?}", pips[now]);
        }
    }
}

/// The light `lit` has over `dark` within `reach` pixels of the point `c` and `from` or more off it: where its middle
/// lies from `c`, each pixel by how much brighter it is, and how much light it is in all.
fn light_round(lit: &Rgb8, dark: &Rgb8, c: (f64, f64), from: f64, reach: f64) -> ((f64, f64), f64) {
    let (mut middle, mut all) = ((0.0, 0.0), 0.0);
    for y in (c.1 - reach) as usize..=(c.1 + reach) as usize {
        for x in (c.0 - reach) as usize..=(c.0 + reach) as usize {
            let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
            if (from..=reach).contains(&dmath::hypot(dx, dy)) {
                let up = luma(lit.px(x, y)) - luma(dark.px(x, y));
                middle = (middle.0 + up * dx, middle.1 + up * dy);
                all += up;
            }
        }
    }
    ((middle.0 / all, middle.1 / all), all)
}

#[test]
fn a_light_lies_round_its_point() {
    // the light round a point and the pool of light behind a word, small and big, round points on a pixel's middle, on
    // its corner and between: its middle is within a quarter of a pixel of the point
    let dark: Rgb8 = Img::filled(W, H, &[20, 20, 20]);
    for (cx, cy) in [
        (147.5, 157.0),
        (148.5, 157.5),
        (180.0, 207.0),
        (59.3, 440.8),
        (200.7, 300.25),
    ] {
        for r in [5.0, 8.0, 20.0, 60.0] {
            let mut round = dark.clone();
            skin::hud_glow(&mut round, (cx, cy), r, [255.0; 3], 0.6);
            let mut pool = dark.clone();
            let on = [0, 0, W as i32, H as i32];
            skin::pool(&mut pool, on, (cx, cy), (r, r), [255.0; 3], 0.6);
            for (what, lit) in [("light", round), ("pool", pool)] {
                let ((x, y), all) = light_round(&lit, &dark, (cx, cy), 0.0, r + 4.0);
                assert!(
                    all > 0.0 && x.abs() <= 0.25 && y.abs() <= 0.25,
                    "the {what} of {r} pixels round ({cx}, {cy}) lies ({x:.2}, {y:.2}) off it"
                );
            }
        }
    }
}

#[test]
fn the_light_round_the_beat_is_centred_on_its_pip() {
    // on each of a turn's eight beats, the light the beat's now has round its pip, past the pip's own ring: its middle
    // is within half a pixel of the pip's, and there is as much of it on every beat (the one's red light but for its
    // colour: compared with the others' by its red)
    let pic = picture_in(0, MOOD);
    let turn = &pic.record().turns[1];
    let beat = (turn.t_end - turn.t_aim) / 8.0;
    let dots = |now: usize| {
        let mut img = plain_page();
        let t = turn.t_aim + (now as f64 + 0.5) * beat;
        pic.screen.hud.dots(&mut img, &mut DrawLog::new(), t, 1.0);
        img
    };
    for now in 0..8 {
        // the same pip while another beat, four pips off, is on
        let (on, off) = (dots(now), dots((now + 4) % 8));
        let c = (180.0 + (now as f64 - 3.5) * 13.0, 157.0);
        let ((x, y), all) = light_round(&on, &off, c, 4.8, 8.6);
        assert!(
            all > 100.0 && x.abs() <= 0.5 && y.abs() <= 0.5,
            "beat {now}: the light ({all:.0}) lies ({x:.2}, {y:.2}) off its pip"
        );
    }
}

#[test]
fn a_bar_draws_whatever_it_is_given() {
    // any share of HP (none, all, more than all, less than none, no number at all), on bars a pixel wide and more,
    // whole on a small picture, over each of its edges and off it: the bar draws, the same as with the share held to
    // 0..1
    let shares = [
        f64::NEG_INFINITY,
        -0.5,
        0.0,
        0.01,
        0.5,
        1.0,
        1.5,
        f64::INFINITY,
        f64::NAN,
    ];
    let held = |v: f64| if v.is_nan() { 0.0 } else { v.clamp(0.0, 1.0) };
    let paper: Rgb8 = Img::filled(60, 20, &[200, 180, 150]);
    let boxes = [
        [10, 4, 11, 16],
        [10, 4, 12, 16],
        [10, 4, 50, 5],
        [10, 4, 50, 16],
        [-10, 4, 30, 16],
        [40, 4, 80, 16],
        [10, -6, 50, 6],
        [10, 14, 50, 26],
        [-60, -30, -20, -18],
        [65, 25, 105, 37],
        [10, 4, 10, 16],
        [50, 16, 10, 4],
    ];
    for bar in [skin::hp_bar, skin::hp_bar_from_right] {
        for b in boxes {
            for (hp, drain) in shares.iter().flat_map(|&hp| shares.map(|drain| (hp, drain))) {
                for popped in [false, true] {
                    let (mut img, mut same) = (paper.clone(), paper.clone());
                    bar(&mut img, b, hp, drain, [230.0, 60.0, 60.0], popped);
                    bar(&mut same, b, held(hp), held(drain), [230.0, 60.0, 60.0], popped);
                    assert!(img == same, "{b:?} at {hp} and {drain}, popped {popped}");
                }
            }
        }
    }
}

#[test]
fn only_the_bars_the_blow_emptied_break() {
    // at every K.O. of the sample, and at two whose blow popped several balls at once (a fan's three and two), while the
    // pieces are white-hot and still in place: the bar of each ball the blow popped is white, the most of it (its pieces
    // have ink edges); every other bar of the beaten side was empty before the blow and stays as it was, cracked and
    // dark, no pixel of it changed (one popped less than its drain ago goes on losing its trail). And a fifth of a
    // second on, as the pieces fly, they are as many as the broken bars had: the side's colour over the bars and round
    // them covers no more than those bars did
    let fan = |a: &str, b: &str, balls, bpm, seed| play(kit(a).expect(a), kit(b).expect(b), balls, bpm, seed);
    let fans = [
        fan("MELLOPHONE", "EUPHONIUM", 4, 140.0, 16904),
        fan("PICCOLO", "BARITONE HORN", 3, 118.0, 20713),
    ];
    let (mut kos, mut empty, mut several) = (0, 0, 0);
    for m in MATCHES.iter().chain(&fans) {
        let Some((_, t_ko, turn)) = ko_shooter(m) else {
            continue;
        };
        let pic = picture_of(Arc::new(m.clone()), art(30));
        let s = m.winner.expect("a K.O. has a winner").other().index();
        let blown: BTreeSet<usize> = (turn.hits.iter())
            .filter(|h| h.popped && h.t == t_ko && m.balls[h.ball].side.index() == s)
            .map(|h| h.ball)
            .collect();
        let balls = team(m, s);
        let [before, at, flying] = [-1e-3, 0.01, 0.2].map(|u| top_bar(&pic, t_ko + u).0);
        let white = |img: &Rgb8, b: [i32; 4]| in_box(img, b).filter(|c| c.iter().all(|&v| v >= 235)).count();
        let mut broken = 0;
        for (j, ball) in balls.iter().enumerate() {
            let b = hud::bar_box(s, j, balls.len());
            let area = ((b[2] - b[0]) * (b[3] - b[1])) as usize;
            let what = format!("{}: ball {ball}'s bar at the K.O.", name(m));
            if blown.contains(ball) {
                assert!(
                    2 * white(&at, b) >= area,
                    "{what}: {} of {area} pixels white",
                    white(&at, b)
                );
                broken += area;
            } else {
                let popped = pic.scene.lives.popped(*ball).expect("popped before the K.O.");
                let changed = in_box(&at, b).zip(in_box(&before, b)).filter(|(a, b)| a != b).count();
                assert!(
                    white(&at, b) == 0 && (changed == 0 || t_ko - popped < 0.4),
                    "{what}, empty since {:.2} s: {} pixels white, {changed} changed",
                    t_ko - popped,
                    white(&at, b)
                );
                empty += 1;
            }
        }
        // the side's colour edge and its name keep out of this box, on the panel's inner side and over and under it
        let (x0, x1) = (hud::bar_box(s, 0, 1)[0], hud::bar_box(s, 0, 1)[2]);
        let own = lifted(pic.art().colors[s].map(f64::from));
        let pieces = in_box(&flying, [x0, 90, x1, 170]).filter(|c| near(c, own, 2.0)).count();
        assert!(
            pieces > 0 && pieces <= broken,
            "{}: {pieces} pixels of pieces from bars of {broken}",
            name(m)
        );
        kos += 1;
        several += usize::from(blown.len() > 1);
    }
    assert!(
        kos >= 10 && empty >= 10 && several == 2,
        "{kos} K.O.s, {empty} bars empty before the blow, {several} blows that popped several balls"
    );
}

#[test]
fn each_ball_standing_has_its_bead_on_the_map() {
    // the map through the whole-page view (its red box runs round the page's edge, clear of the balls), just before each
    // aim of matches of 1 to 4 a side: where a ball stands (two fifteenths of the page's size) lies a bead in its side's
    // colours, lit at its top and shaded at its foot, and none of the other side's; where one popped neither, for there
    // its rest lies in ink
    let (mut standing, mut out) = (0, 0);
    for k in [0, 1, 2, 3, 13] {
        let pic = picture_in(k, MOOD);
        let m = pic.record();
        // a bead's three tones, as the kit's lit pip has them
        let tones = (pic.art().colors)
            .map(|c| lifted(c.map(f64::from)))
            .map(|c| [(0.9, 30.0), (0.9, 60.0), (0.55, 6.0)].map(|(k, up)| c.map(|v| (v * k + up).min(255.0))));
        for turn in m.turns.iter().filter(|turn| m.t_ko.is_none_or(|ko| turn.t_aim < ko)) {
            let p = turn.t_aim - 1e-3;
            let d = Draw {
                pic: &pic,
                p,
                view: WHOLE,
            };
            if World::new(&d, None).dim > 0.0 || p < pic.screen.times.landed {
                continue;
            }
            let map = map_at(&pic, p, WHOLE);
            for (ball, b) in m.balls.iter().enumerate() {
                let c = (22.0 + b.x * 2.0 / 15.0, 414.0 + b.y * 2.0 / 15.0);
                let (x, y) = (c.0.floor() as i32, c.1.floor() as i32);
                let on = |s: usize| {
                    in_box(&map, [x - 3, y - 3, x + 4, y + 4])
                        .filter(|c| tones[s].iter().any(|&tone| near(c, tone, 12.0)))
                        .count()
                };
                let (own, other) = (on(b.side.index()), on(1 - b.side.index()));
                let what = format!("{} at {p:.2}: ball {ball}", name(m));
                if pic.scene.lives.popped(ball).is_none_or(|t| p < t) {
                    assert!(
                        own >= 14 && other == 0,
                        "{what} stands: {own} of its colour, {other} of the other's"
                    );
                    standing += 1;
                } else {
                    assert!(
                        own == 0 && other == 0,
                        "{what} popped: {own} of its colour, {other} of the other's"
                    );
                    out += 1;
                }
            }
        }
    }
    assert!(standing > 100 && out > 30, "{standing} beads, {out} balls popped");
}

#[test]
fn the_panels_are_see_through() {
    // mood A: each side's panel of the top bar where nothing is drawn on it (inside, clear of the words, the bars and
    // the pills) is three levels brighter or more with the lit page under it (the page's middle at zoom 1) than with
    // the desk (the whole page's view), and still an ink panel: darker than 90
    let pic = picture_in(0, MOOD_A);
    let turn = &pic.record().turns[1];
    let t = turn.t_aim + 0.2;
    let inside = |view: (f64, f64, f64)| -> [f64; 2] {
        let (mut img, mut log) = pic.draw(picture_time(pic.record(), t), view);
        pic.screen.hud.top_bar(&mut img, &mut log, &pic, t, 1.0);
        [[110, 134, 172, 143], [188, 134, 250, 143]].map(|b| mean(&in_box(&img, b).map(luma).collect::<Vec<f64>>()))
    };
    let (page, desk) = (inside((360.0, 320.0, 1.0)), inside(WHOLE));
    for s in 0..2 {
        assert!(
            page[s] >= desk[s] + 3.0 && page[s] < 90.0,
            "side {s}'s panel: {:.1} over the page, {:.1} over the desk",
            page[s],
            desk[s]
        );
    }
}

#[test]
fn dark_sides_still_read() {
    // a near-black side and a cream one: each name holds a pixel of luma 110 or more and pixels of the font's outline,
    // each full bar stands 60 levels or more over an empty one's well, and each pill that is ready reads: its word a
    // luma over 200, on an outline
    let m = Arc::new(MATCHES[2].clone());
    let art = BarArt {
        colors: [[24, 20, 30], [250, 246, 236]],
        ..art(30)
    };
    let pic = picture_of(m.clone(), art);
    let well = luma(&[40, 30, 52]);
    // just after the first turn's aim, all of the balls whole
    let (img, log) = top_bar(&pic, m.turns[0].t_aim + 0.2);
    for (s, side_name) in ["FLUTE", "CLARINET"].iter().enumerate() {
        let b = label_in(&log, side_name);
        let on = [b.x0 - 1, b.y0 - 1, b.x1 + 1, b.y1 + 1];
        assert!(
            in_box(&img, on).any(|c| luma(c) >= 110.0),
            "{side_name}: no light pixel"
        );
        let outline = in_box(&img, on).filter(|c| *c == OUTLINE).count();
        assert!(outline > 40, "{side_name}: {outline} pixels of outline");
        let n = team(&m, s).len();
        let [x0, y0, x1, y1] = hud::bar_box(s, 0, n);
        let middle = mean(&in_box(&img, [x0, y0 + 4, x1, y1 - 4]).map(luma).collect::<Vec<f64>>());
        assert!(middle >= well + 60.0, "{side_name}'s full bar: {middle:.1}");
    }
    let unlocked = (m.unlocks.iter()).find(|u| u.level == Level::Lv2).expect("an LV2").t + 0.05;
    let (img, log) = top_bar(&pic, unlocked);
    let words: Vec<&Noted> = log.boxes.iter().filter(|b| b.info == "LV2").collect();
    assert_eq!(words.len(), 2);
    for (s, b) in words.iter().enumerate() {
        let side = [Side::A, Side::B][s];
        if pic.screen.hud.pill(&m, side, Level::Lv2, unlocked) == Pill::Ready {
            let light = in_box(&img, [b.x0, b.y0, b.x1, b.y1])
                .filter(|c| luma(c) > 200.0)
                .count();
            assert!(light > 25, "side {s}'s LV2: {light} light pixels");
        }
    }
}

#[test]
fn a_special_lights_its_pill_as_it_fires() {
    // over every match of the sample: while a side fires a special its pill shows it active, from the turn's aim to its
    // end, whatever the unlock time says: a low special can become ready at the very aim it is fired at (the damage
    // left on a ball goes off there), so its pill was never lit before. Its other pills are not active then, the other
    // side's neither, and none is active between
    let (mut fired, mut at_the_aim) = (0, 0);
    for m in MATCHES.iter() {
        let hud = Hud::new(m, f64::INFINITY);
        for turn in &m.turns {
            let fires = match turn.play {
                Play::Special { level, .. } => Some((turn.side, level)),
                _ => None,
            };
            for t in [turn.t_aim, turn.t_aim + 1e-3, turn.t_one, turn.t_end - 1e-3] {
                for side in [Side::A, Side::B] {
                    for level in [Level::Lv2, Level::Lv3, Level::Low] {
                        let active = hud.pill(m, side, level, t) == Pill::Active;
                        assert_eq!(
                            active,
                            fires == Some((side, level)),
                            "{}: turn {} at {t}: {side:?}'s {level:?}",
                            name(m),
                            turn.n
                        );
                    }
                }
            }
            let Some((side, level)) = fires else {
                continue;
            };
            fired += 1;
            let unlocks_here =
                (m.unlocks.iter()).any(|u| u.side == side && u.level == level && (u.t - turn.t_aim).abs() < 1e-9);
            let before = hud.pill(m, side, level, turn.t_aim - 1e-6);
            let want = if unlocks_here { Pill::Locked } else { Pill::Ready };
            assert_eq!(before, want, "{}: turn {}'s {level:?} before its aim", name(m), turn.n);
            at_the_aim += usize::from(unlocks_here);
            assert_eq!(
                hud.pill(m, side, level, turn.t_end),
                Pill::Locked,
                "{}: turn {}'s {level:?} once it is over",
                name(m),
                turn.n
            );
        }
    }
    assert!(
        fired > 200 && at_the_aim > 0,
        "{fired} specials, {at_the_aim} ready at their own aim"
    );
}

#[test]
fn the_longest_names_fit() {
    // the two longest names, 1 and 4 a side: each is whole on its panel, inside its padding and clear of the total
    // under it, in light letters on their outline
    let names = ["SUB-CONTRABASS SAX", "CONTRABASS CLARINET"];
    let [a, b] = names.map(|fighter| kit(fighter).expect(fighter));
    for balls in [1, 4] {
        let m = Arc::new(play(a, b, balls, 118.0, 7));
        let art = BarArt {
            names: names.map(String::from),
            ..art(30)
        };
        let pic = picture_of(m.clone(), art);
        let (img, log) = top_bar(&pic, m.turns[0].t_aim + 0.2);
        let totals: Vec<&Noted> = log.boxes.iter().filter(|b| b.info == "1000").collect();
        assert_eq!(totals.len(), 2, "{balls} a side: the totals");
        for (s, fighter) in names.iter().enumerate() {
            let b = label_in(&log, fighter);
            let (x0, x1) = [(20, 176), (184, 340)][s];
            assert!(b.x0 >= x0 + 8 && b.x1 <= x1 - 8 && b.y0 > 101, "{fighter}: {b:?}");
            let total = totals[s];
            assert!(b.y1 + 2 < total.y0, "{fighter} over its total: {b:?}, {total:?}");
            // a letter of the font is 10 pixels at the least
            let light = in_box(&img, [b.x0, b.y0, b.x1, b.y1])
                .filter(|c| luma(c) >= 100.0)
                .count();
            assert!(light >= 10 * (fighter.len() - 1), "{fighter}: {light} light pixels");
            let outline = in_box(&img, [b.x0 - 1, b.y0 - 1, b.x1 + 1, b.y1 + 1])
                .filter(|c| *c == OUTLINE)
                .count();
            assert!(outline > light, "{fighter}: {outline} pixels of outline");
        }
    }
}

#[test]
fn the_map_shows_the_lit_page() {
    // the stage light (mood B), the camera over the page's right half: the map's page has a dozen levels of luma or
    // more, and is brighter where the pool is than at the page's far corner; the bites and the pops of the match show
    // on it, the balls still standing too
    let pic = picture_in(3, MOOD_B);
    let m = pic.record();
    let view = (520.0, 330.0, 1.0);
    let img = map_at(&pic, first_aim(&pic), view);
    let [x0, y0, x1, y1] = minimap::MAP;
    let inside = [x0 + 1, y0 + 1, x1 - 1, y1 - 1];
    let levels: BTreeSet<i64> = in_box(&img, inside).map(|c| luma(c).round() as i64).collect();
    assert!(levels.len() >= 12, "{} levels of luma", levels.len());
    // the median round a page point, so a note there does not count
    let round = |x: f64, y: f64| {
        let (sx, sy) = (22 + (x * 2.0 / 15.0) as i32, 414 + (y * 2.0 / 15.0) as i32);
        let mut lumas: Vec<f64> = in_box(&img, [sx - 4, sy - 4, sx + 5, sy + 5]).map(luma).collect();
        lumas.sort_by(f64::total_cmp);
        lumas[lumas.len() / 2]
    };
    let d = Draw {
        pic: &pic,
        p: first_aim(&pic),
        view,
    };
    let (ax, ay) = World::new(&d, None).aim;
    let (pool, far) = (round(ax, ay), round(45.0, 600.0));
    assert!(pool >= far + 30.0, "the pool {pool:.1}, the far corner {far:.1}");
    // the page changes with the match
    let late = map_at(&pic, m.turns[m.turns.len() - 1].t_one - 0.1, view);
    let changed = in_box(&img, inside)
        .zip(in_box(&late, inside))
        .filter(|(a, b)| (luma(a) - luma(b)).abs() > 25.0)
        .count();
    assert!(changed > 40, "{changed} pixels of the map changed by the last turn");
}

#[test]
fn the_maps_frame_leaves_the_clefs_whole() {
    // each staff's clef stands from 18 to 42 page units across, four columns of the map from the page's edge: in each
    // of them the map shows its ink, darker by far than the same column between that clef and the next, where the frame
    // covered one it would be as dark all the way down
    let pic = picture_in(0, MOOD);
    // the camera's red box over the page's right half, clear of the clefs
    let map = map_at(&pic, first_aim(&pic), (520.0, 330.0, 1.0));
    let row = |y: f64| (414.0 + y * 2.0 / 15.0).floor() as usize;
    for staff in 0..5 {
        let top = 78.0 + 108.0 * f64::from(staff);
        for x in 24..28 {
            let darkest = |from: f64, to: f64| {
                (row(from)..row(to))
                    .map(|y| luma(map.px(x, y)))
                    .fold(f64::MAX, f64::min)
            };
            let (ink, paper) = (darkest(top - 18.0, top + 52.0), darkest(top + 60.0, top + 86.0));
            assert!(
                ink <= paper - 12.0,
                "staff {staff}, column {x}: the clef {ink:.0} on paper of {paper:.0}"
            );
        }
    }
}

#[test]
fn a_lights_out_dims_the_map() {
    // the map is lit by the frame's own lights, so a lights-out has it at half its light or less, page and balls both
    let (k, turn) = lights_out();
    let pic = picture_in(k, MOOD);
    let turn = &pic.record().turns[turn];
    let beat = pic.record().clock.bar / 4.0;
    let [x0, y0, x1, y1] = minimap::MAP;
    let light = |p: f64| {
        let img = map_at(&pic, p, (360.0, 320.0, 0.8));
        mean(
            &in_box(&img, [x0 + 2, y0 + 2, x1 - 2, y1 - 2])
                .map(luma)
                .collect::<Vec<f64>>(),
        )
    };
    let (before, dark) = (light(turn.t_aim - 1e-3), light(turn.t_aim + 3.2 * beat));
    assert!(
        dark <= 0.55 * before,
        "the map {before:.1} before, {dark:.1} in the dark"
    );
}

/// What the turns of `m` put on their own side's balls while the follow cam is at one of its keys `keys`, by the key's
/// number: a page point and what is there. Read from the record: a dome's ball, from its turn's aim to an eighth after
/// the dome stands; each wall a cover writes and the ball it stands 60 units in front of, from its turn's aim to two
/// beats after its one; a ball that gets HP back, for a beat. The camera is at a key as it passes it and while it holds
/// its view to the next.
pub(super) fn own_side(m: &Match, keys: &[CamKey]) -> Vec<(usize, [f64; 2], &'static str)> {
    let beat = m.clock.bar / 4.0;
    let mut shows: Vec<(f64, f64, [f64; 2], &str)> = Vec::new();
    for turn in &m.turns {
        for st in &turn.status {
            let at = [m.balls[st.ball].x, m.balls[st.ball].y];
            match st.what {
                StatusKind::Shield => shows.push((turn.t_aim, st.t + beat / 2.0, at, "a dome")),
                StatusKind::Healed(_) => shows.push((st.t, st.t + beat, at, "a healed ball")),
                _ => {}
            }
        }
        for piece in (turn.writes.iter().map(|w| w.piece)).filter(|_| form_of(turn) == Some(Form::Cover)) {
            let (from, to) = (turn.t_aim, turn.t_one + 2.0 * beat);
            shows.push((from, to, [piece.x, piece.y], "a cover's wall"));
            let behind = m
                .balls
                .iter()
                .filter(|b| b.side == turn.side && b.y == piece.y && (b.x - piece.x).abs() < 60.5);
            shows.extend(behind.map(|b| (from, to, [b.x, b.y], "a covered ball")));
        }
    }
    let mut out = Vec::new();
    for (k, key) in keys.iter().enumerate() {
        let held = keys.get(k + 1).filter(|next| next.view() == key.view());
        let until = held.map_or(key.t, |next| next.t);
        out.extend(
            (shows.iter())
                .filter(|&&(from, to, ..)| from < until && key.t < to)
                .map(|&(_, _, at, what)| (k, at, what)),
        );
    }
    out
}

#[test]
fn the_map_gives_way_to_what_a_turn_puts_on_a_ball() {
    // over the sample, and fights of TURNTABLES (REWIND gives HP back) and CONTRABASS CLARINET (a cover): at no key the
    // camera is at while it shows is a dome, a cover's wall, the ball behind it or a healed ball under the map (any of
    // a ball's disc there, as it is drawn) with more than a quarter of the map showing, though each of the four stands
    // in the map's corner at some of them, zoomed in to where the whole map would show. And it goes and comes as ever
    // (`the_map_fades_with_the_zoom`): only while the camera moves, never faster than an eased fade over an eighth note
    let extra = |fighter: &str, seeds: std::ops::Range<u64>| -> Vec<Match> {
        let (a, b) = (kit(fighter).expect(fighter), kit("DRUMS").expect("DRUMS"));
        seeds.map(|seed| play(a, b, 3, 118.0, seed)).collect()
    };
    let rewinds = extra("TURNTABLES", 0..24);
    let covers = extra("CONTRABASS CLARINET", 0..8);
    let [x0, y0, x1, y1] = minimap::MAP.map(f64::from);
    let mut cornered = BTreeMap::new();
    for m in MATCHES.iter().chain(&rewinds).chain(&covers) {
        let (keys, framing) = framed_plan(m);
        let fade = minimap::Fade::new(m, &keys, &framing);
        for (k, [x, y], what) in own_side(m, &keys) {
            let (key, shown) = (keys[k], fade.at(keys[k].t));
            let (sx, sy) = to_screen(key.view(), x, y);
            if dmath::hypot(sx - sx.clamp(x0, x1), sy - sy.clamp(y0, y1)) > drawn_r(key.z) {
                continue;
            }
            assert!(
                shown <= 0.25,
                "{}: {what} at ({x}, {y}) under the map at {:.2} s, {shown:.2} of it showing",
                name(m),
                key.t
            );
            *cornered.entry(what).or_insert(0) += usize::from(minimap::by_zoom(key.z) == 1.0);
        }
        let most = 1.875 / (m.clock.bar / 8.0 * 30.0) + 1e-12;
        for f in 1..1830 {
            let (t0, t1) = (f64::from(f - 1) / 30.0, f64::from(f) / 30.0);
            let (step, held) = (fade.at(t1) - fade.at(t0), cam_at(&keys, t0) == cam_at(&keys, t1));
            assert!(
                step.abs() <= most && (step == 0.0 || !held),
                "{}: the map changes by {step:.3} at {t1:.2} s",
                name(m)
            );
        }
    }
    assert!(
        cornered.len() == 4 && cornered.values().all(|&n| n > 0),
        "under the whole map: {cornered:?}"
    );
}

#[test]
fn the_banner_is_an_ink_panel() {
    // halfway through the aim bar of the sample's first specials of each side: the banner's box is an ink panel's (its
    // edge all along its top), its words light on their outline, and a bar in the side's colour stands on its outer
    // side
    let mut seen = BTreeSet::new();
    let pic = picture_in(0, MOOD);
    let m = pic.record();
    for turn in turn_shots(m) {
        let Play::Special { name: special, .. } = &turn.play else {
            continue;
        };
        if !seen.insert(turn.side.index()) {
            continue;
        }
        let d = Draw {
            pic: &pic,
            p: turn.t_aim + m.clock.bar / 2.0,
            view: WHOLE,
        };
        let (mut img, mut log) = (plain_page(), DrawLog::new());
        specials::banner(&mut img, &mut log, &d);
        let b = (log.boxes.iter())
            .find(|b| b.kind == Kind::Panel && b.info == "special banner")
            .expect("the banner");
        assert!(
            (b.x0..b.x1).all(|x| img.px(x as usize, b.y0 as usize) == PANEL_EDGE),
            "{special}'s edge"
        );
        let words = label_in(&log, special);
        let on = [words.x0 - 1, words.y0 - 1, words.x1 + 1, words.y1 + 1];
        let light = in_box(&img, on).filter(|c| luma(c) > 200.0).count();
        let outline = in_box(&img, on).filter(|c| *c == OUTLINE).count();
        assert!(
            light > 100 && outline > 100,
            "{special}: {light} light, {outline} outline"
        );
        let own = lifted(pic.art().colors[turn.side.index()].map(f64::from));
        let x = if turn.side == Side::A { b.x0 + 2 } else { b.x1 - 3 };
        let middle = img.px(x as usize, ((b.y0 + b.y1) / 2) as usize);
        assert!(near(middle, own, 2.0), "{special}'s bar: {middle:?}");
    }
    assert_eq!(seen.len(), 2, "a special of each side");
}

#[test]
fn the_screens_parts_keep_to_their_panels() {
    // the top bar, the beat dots, the mini-map and a special's banner, each alone on a plain page at each turn's aim,
    // through its aim bar, on its one and at its end until the K.O.: all a part draws lies on its panels as the log has
    // them and on their drop shadows, two pixels down and right, and its words, outline and all, lie inside a panel
    let mut drawn = [0; 4];
    for k in [0, 1, 13] {
        let pic = picture_in(k, MOOD);
        let m = pic.record();
        for turn in &m.turns {
            for t in [turn.t_aim, turn.t_aim + 0.4, turn.t_one, turn.t_end - 1e-3] {
                if m.t_ko.is_some_and(|ko| ko <= t) {
                    continue;
                }
                let d = Draw {
                    pic: &pic,
                    p: picture_time(m, t),
                    view: pic.camera(t),
                };
                for (part, count) in drawn.iter_mut().enumerate() {
                    let (mut img, mut log) = (plain_page(), DrawLog::new());
                    match part {
                        0 => pic.screen.hud.top_bar(&mut img, &mut log, &pic, t, 1.0),
                        1 => pic.screen.hud.dots(&mut img, &mut log, t, 1.0),
                        2 => pic.screen.map.draw(&mut img, &mut log, &pic, d.p, d.view, 1.0),
                        _ => specials::banner(&mut img, &mut log, &d),
                    }
                    let (panels, words): (Vec<Noted>, Vec<Noted>) =
                        log.boxes.into_iter().partition(|b| b.kind == Kind::Panel);
                    let what = format!("{} at {t}: part {part}", name(m));
                    let holds = |b: &Noted, x: i32, y: i32, by: i32| {
                        (b.x0..b.x1 + by).contains(&x) && (b.y0..b.y1 + by).contains(&y)
                    };
                    for (y, x) in (0..H as i32).flat_map(|y| (0..W as i32).map(move |x| (y, x))) {
                        if img.px(x as usize, y as usize) != [200, 180, 150] {
                            assert!(panels.iter().any(|b| holds(b, x, y, 2)), "{what} draws at ({x}, {y})");
                        }
                    }
                    for w in &words {
                        assert!(
                            (panels.iter()).any(|b| holds(b, w.x0 - 1, w.y0 - 1, 0) && holds(b, w.x1, w.y1, 0)),
                            "{what}: {w:?}"
                        );
                    }
                    *count += panels.len();
                }
            }
        }
    }
    assert!(drawn.iter().all(|&n| n > 20), "{drawn:?} panels");
}

// ------------------------------------------------------------------------------------------------ the cards (V8)
use super::cards::{CARD_Y, PHOTO_H};
use super::tests::{ko_shooter, request_art};
use crate::boxlook::text::big_text;
use crate::config::safe_overshoot;

/// The screen over the page at the video's time `t` on a plain page: on the cards' time, what a card writes and
/// draws over the finished frame.
fn screen_at(pic: &BarPicture, t: f64) -> (Rgb8, DrawLog) {
    let (mut img, mut log) = (plain_page(), DrawLog::new());
    pic.screen(&mut img, &mut log, t, pic.camera(t), None);
    (img, log)
}

/// The winner photo's panels in the log.
fn photo_panels(log: &DrawLog) -> Vec<[i32; 4]> {
    (log.boxes.iter())
        .filter(|b| b.kind == Kind::Panel && b.info == "winner card")
        .map(|b| [b.x0, b.y0, b.x1, b.y1])
        .collect()
}

/// How far the point `c` lies from the box `b`: 0 inside it.
fn off_box(c: (f64, f64), b: [i32; 4]) -> f64 {
    let [x0, y0, x1, y1] = b.map(f64::from);
    dmath::hypot((x0 - c.0).max(c.0 - x1).max(0.0), (y0 - c.1).max(c.1 - y1).max(0.0))
}

/// The times of the picture's frames from `from` to `to`, at its frames a second.
fn frame_times(pic: &BarPicture, from: f64, to: f64) -> impl Iterator<Item = f64> + use<> {
    let fps = f64::from(pic.fps());
    ((from * fps).ceil() as usize..=((to * fps).floor() as usize).min(pic.nf() - 1)).map(move |f| f as f64 / fps)
}

/// Every ball the frame at the video's time `t` shows, on the line-up card, flying or standing on the page: its number,
/// its middle on the screen and the radius it is drawn at.
fn balls_at(pic: &BarPicture, t: f64) -> Vec<(usize, (f64, f64), f64)> {
    let view = pic.camera(t);
    let d = Draw {
        pic,
        p: picture_time(pic.record(), t),
        view,
    };
    let standing = balls::on_page(&d)
        .into_iter()
        .map(|b| (b.ball, d.at(b.at.0, b.at.1), b.r));
    (pic.screen.cards.lineup.rows.iter())
        .filter_map(|row| (pic.screen.cards.ball_at(pic, row, t, view)).map(|(c, r, k)| (row.ball, c, r * k)))
        .chain(standing)
        .collect()
}

/// Whether the match's `ball` wears a dome when the last turn has ended.
fn ends_domed(m: &Match, ball: usize) -> bool {
    (m.turns.iter().flat_map(|turn| &turn.status))
        .filter(|st| st.ball == ball)
        .fold(false, |on, st| match st.what {
            StatusKind::Shield => true,
            StatusKind::ShieldBroken => false,
            _ => on,
        })
}

#[test]
fn the_card_reads_in_both_moods() {
    // frame 0's sheet, 8 pixels in from its edge, its words and its balls (with their shadows) masked out: its median
    // luma is 140 or more in mood B and 170 or more in mood A, and 225 at the most (look spike 2: paper brighter than
    // that burns); under the desk lamp the paper round the stamp, at the top of the sheet, is as bright within a tenth:
    // the kit's scrim, which darkens the top of a frame for its words, is not on the card. And frame 0 is the same at
    // 30 and at 60 fps
    for (mood, least) in [(MOOD_A, 170.0), (MOOD_B, 140.0)] {
        for k in [0, 2, 3] {
            let pic = picture_in(k, mood);
            let (img, log) = pic.frame_logged(0);
            let balls: Vec<((f64, f64), f64)> = (pic.screen.cards.lineup.rows.iter())
                .map(|row| (row.at, 1.7 * f64::from(row.r)))
                .collect();
            // the bare paper's luma on the rows `rows`: its median, and of how many pixels
            let paper = |rows: std::ops::Range<i32>| {
                let mut lumas: Vec<f64> = rows
                    .flat_map(|y| (8..W as i32 - 8).map(move |x| (x, y)))
                    .filter(|&(x, y)| {
                        let at = (f64::from(x) + 0.5, f64::from(y) + 0.5);
                        let word = |b: &Noted| (b.x0 - 3..b.x1 + 3).contains(&x) && (b.y0 - 3..b.y1 + 3).contains(&y);
                        !log.boxes.iter().any(word)
                            && !balls.iter().any(|&(c, r)| dmath::hypot(at.0 - c.0, at.1 - c.1) < r)
                    })
                    .map(|(x, y)| luma(img.px(x as usize, y as usize)))
                    .collect();
                lumas.sort_by(f64::total_cmp);
                (lumas[lumas.len() / 2], lumas.len())
            };
            let (y0, y1) = (CARD_Y.0 + 8, CARD_Y.1 - 8);
            let ((median, n), (top, _)) = (paper(y0..y1), paper(y0..y0 + 30));
            assert!(n > 60_000, "{n} pixels of the sheet");
            assert!(
                (least..=225.0).contains(&median),
                "mood {}, match {k}: the sheet's median luma is {median:.1}",
                mood.tag
            );
            assert!(
                mood != MOOD_A || top >= 0.9 * median,
                "match {k}: the paper round the stamp is {top:.1}, the whole sheet {median:.1}"
            );
            let m = Arc::new(MATCHES[k].clone());
            let at60 = picture_of(m, BarArt { mood, ..art(60) });
            assert!(at60.frame(0) == img, "mood {}, match {k}: frame 0 at 60 fps", mood.tag);
        }
    }
}

#[test]
fn the_cards_balls_keep_their_shadows_close() {
    // on the line-up card, all the way out to the page and all the way back, in both moods, each ball the card shows
    // casts its shadow on what lies under it, as the balls on the page do (the owner's 17:36Z note): the darkness of
    // the shadow it casts has its centre within 0.3 drawn radii of the ball's middle, away from the key, and none of it
    // reaches two radii out. It is there on the frame before the ball lands as on the frame it lands on. And the sheet
    // shows it: on the cover the paper just outside each ball's rim on the far side of the key is darker than the paper
    // two radii out
    for mood in [MOOD_A, MOOD_B] {
        let pic = picture_in(2, mood);
        let times = &pic.screen.times;
        let (beat, out, back) = (pic.record().clock.bar / 4.0, times.landed, times.leaves);
        let mut seen = 0;
        for t in [
            0.0,
            out - 0.5 * beat,
            out - 1e-3,
            out,
            back + 0.3 * beat,
            back + 0.9 * beat,
        ] {
            let (p, view) = (picture_time(pic.record(), t), pic.camera(t));
            let d = Draw { pic: &pic, p, view };
            let w = World::new(&d, Some(t));
            let shown = balls_at(&pic, t);
            for &(ball, c, r) in shown.iter().filter(|&&(_, _, r)| r >= 8.0) {
                let what = format!("mood {} at {t:.3}: ball {ball}", mood.tag);
                // no other ball's shade within reach of its own
                if (shown.iter()).any(|&(o, at, _)| o != ball && dmath::hypot(at.0 - c.0, at.1 - c.1) < 4.1 * r) {
                    continue;
                }
                let (mut sum, mut at, mut far) = (0.0, (0.0, 0.0), 0.0_f64);
                let n = (2.4 * r) as i32;
                for (dx, dy) in (-n..=n).flat_map(|dy| (-n..=n).map(move |dx| (f64::from(dx), f64::from(dy)))) {
                    let (x, y) = to_page(view, c.0 + dx, c.1 + dy);
                    let (shadow, _) = w.ball_shade(x, y, 0.0);
                    (sum, at) = (sum + shadow, (at.0 + shadow * dx, at.1 + shadow * dy));
                    if shadow > 0.0 {
                        far = far.max(dmath::hypot(dx, dy) / r);
                    }
                }
                assert!(sum > r * r, "{what} casts no shadow");
                let off = (at.0 / sum / r, at.1 / sum / r);
                let (px, py) = to_page(view, c.0, c.1);
                let away = off.0 * (px - w.key[0]) + off.1 * (py - w.key[1]);
                assert!(
                    dmath::hypot(off.0, off.1) <= 0.305 && away > 0.0 && far < 2.0,
                    "{what}: its shadow lies {off:?} radii off and reaches {far:.2}"
                );
                seen += 1;
            }
        }
        assert!(seen >= 12, "mood {}: {seen} shadows", mood.tag);
        let (img, _) = pic.frame_logged(0);
        for row in &pic.screen.cards.lineup.rows {
            let r = f64::from(row.r);
            // the paper from `lo` to `hi` radii out, toward the lower right (the key hangs up on the left)
            let paper = |lo: f64, hi: f64| {
                let v: Vec<f64> = ring_px(row.at, lo * r, hi * r)
                    .filter(|&(x, y)| {
                        let (dx, dy) = (x as f64 + 0.5 - row.at.0, y as f64 + 0.5 - row.at.1);
                        dx > 0.3 * dy && dy > 0.3 * dx
                    })
                    .map(|(x, y)| luma(img.px(x, y)))
                    .collect();
                mean(&v)
            };
            let (at_the_rim, out) = (paper(1.12, 1.3), paper(1.9, 2.3));
            assert!(
                at_the_rim < 0.93 * out,
                "mood {}: row {}: the paper at the rim {at_the_rim:.1}, further out {out:.1}",
                mood.tag,
                row.number
            );
        }
    }
}

/// What [`check_photo`] finds of a match's winner photo.
struct Photo {
    /// On how many of the frames it looks at the close-up stands still.
    still: usize,
    /// How tall the photo's panel is.
    tall: i32,
    /// How far into a panel or its shadow the winner's ball goes at the most, standing in front of it (pixels).
    deep: f64,
}

/// Checks the winner photo of the match `m`, of a requested fight where `request`, at the photo's own frames as it comes
/// in, as it stands and over the last bar until it has gone:
///
/// - none of what the photo draws lies on the ball the K.O.'s close-up is on, not one pixel, wherever the camera has it
///   by then;
/// - while the close-up stands still, the ball's whole dome (if it wears one, 1.25 of its radius out and its rim) is
///   clear of the photo's panels and their shadows, on this frame's camera and on the last's and the next's, so both
///   are seen whole; and so it is where the camera has the ball as its way back starts, or as the photo comes where
///   that is later, though after a K.O. that late the close-up never stands still;
/// - every panel is inside the safe zone, all the photo draws lies on its panels and their drop shadows, and every word
///   on a panel.
///
/// What the photo is like; `None` for a match without it.
fn check_photo(m: &Match, request: bool) -> Option<Photo> {
    let pic = picture_of(Arc::new(m.clone()), if request { request_art(30) } else { art(30) });
    let (from, until) = pic.screen.times.winner?;
    let what = format!("{}{}", name(m), if request { ", requested" } else { "" });
    let (by, _, _) = ko_shooter(m).expect("the K.O.'s shooter");
    let ball = &m.balls[by];
    assert_eq!(Some(ball.side), m.winner, "{what}");
    let (bar, last) = (m.clock.bar, pic.screen.times.last);
    // the ball's middle on the screen through a view, and how far round it its glass reaches, or the dome it wears
    let seen = |view: (f64, f64, f64)| {
        let r = drawn_r(view.2);
        let far = if ends_domed(m, by) { 1.45 * r } else { 1.05 * r };
        (to_screen(view, ball.x, ball.y), far)
    };
    let rest = photo_panels(&screen_at(&pic, (from + until) / 2.0).1);
    let (at, far) = seen(pic.camera(last.max(from)));
    for b in &rest {
        let off = off_box(at, hud::shaded(*b));
        assert!(
            off >= far,
            "{what}: the panel {b:?} rests {off:.1} from the ball's middle, which reaches {far:.1} out"
        );
    }
    let (mut still, mut deep) = (0, 0.0_f64);
    let times = (frame_times(&pic, from, from + bar / 8.0))
        .chain([(from + last) / 2.0].into_iter().filter(|&t| t > from))
        .chain(frame_times(&pic, (last - bar / 4.0).max(from), until).step_by(2));
    for t in times {
        let (img, log) = screen_at(&pic, t);
        let panels = photo_panels(&log);
        if panels.is_empty() {
            assert!(pic.screen.times.winner_card(t) < 0.05, "{what} at {t}: no photo");
            continue;
        }
        let what = format!("{what} at {t:.3} (from {from:.3}, last bar {last:.3})");
        // whether a pixel is on a panel, or on its shadow, `more` pixels right and down of it
        let on = |x: i32, y: i32, more: i32| {
            (panels.iter()).any(|b| (b[0]..b[2] + more).contains(&x) && (b[1]..b[3] + more).contains(&y))
        };
        let (c, r) = (to_screen(pic.camera(t), ball.x, ball.y), drawn_r(pic.camera(t).2));
        let mut covered = 0;
        for (x, y) in (0..(H * W) as i32).map(|i| (i % W as i32, i / W as i32)) {
            if img.px(x as usize, y as usize) != [200, 180, 150] {
                assert!(on(x, y, 2), "{what} draws at ({x}, {y})");
                let off = dmath::hypot(f64::from(x) + 0.5 - c.0, f64::from(y) + 0.5 - c.1);
                covered += usize::from(off <= r - 0.5);
            }
        }
        assert_eq!(covered, 0, "{what}: the photo covers the winner's ball");
        deep = (panels.iter())
            .map(|b| r - off_box(c, hud::shaded(*b)))
            .fold(deep, f64::max);
        let views = [-1.0, 0.0, 1.0].map(|f| pic.camera(t + f / f64::from(pic.fps())));
        if views.iter().all(|v| v.2 == Z_KO) {
            for (v, b) in views.iter().flat_map(|v| panels.iter().map(move |b| (v, b))) {
                let (at, far) = seen(*v);
                let off = off_box(at, hud::shaded(*b));
                assert!(off >= far, "{what}: the panel {b:?} is {off:.1} from the ball's middle");
            }
            still += 1;
        }
        for b in &panels {
            assert_eq!(safe_overshoot(b[0], b[1], b[2], b[3]), 0, "{what}: the panel {b:?}");
        }
        for w in log.boxes.iter().filter(|b| b.kind == Kind::Label) {
            assert!(
                on(w.x0, w.y0, 0) && on(w.x1 - 1, w.y1 - 1, 0),
                "{what}: {w:?} on no panel"
            );
        }
    }
    let tall = rest[0][3] - rest[0][1];
    Some(Photo { still, tall, deep })
}

#[test]
fn the_photo_never_cuts_the_winners_ball() {
    // over every match of the sample with a winner photo, half of them with a request, the photo stands as it should to
    // the ball the K.O.'s close-up shows and to the safe zone ([`check_photo`]); and the sample has photos on the
    // shortest panel and on the tallest
    let photos: Vec<Photo> = (MATCHES.iter().enumerate())
        .filter_map(|(k, m)| check_photo(m, k % 2 == 0))
        .collect();
    let still: usize = photos.iter().map(|p| p.still).sum();
    assert!(
        photos.len() >= 25 && still >= 100,
        "{} photos, {still} frames of a still close-up",
        photos.len()
    );
    let heights: BTreeSet<i32> = photos.iter().map(|p| p.tall).collect();
    let (least, most) = (heights.first(), heights.last());
    assert_eq!((least, most), (Some(&PHOTO_H.0), Some(&PHOTO_H.1)), "{heights:?}");
}

#[test]
fn the_photo_keeps_clear_of_the_winners_ball_after_a_late_ko() {
    // after a K.O. in the video's last turn the close-up ends as the last bar starts, or never comes: the photo keeps
    // clear of the ball that made the last hit all the same ([`check_photo`]), with a request and without. The K.O. is on
    // beat 3 of the bar before the last, of 40 bars, that ball up on the page's row 100, where the photo stands when it
    // knows of no ball; on beat 4, of 42 bars; and on the eighth after it. After the last two the photo comes with the
    // camera on its way back, and is placed for the ball's way from there on: it goes into no panel at all
    let mut high = MATCHES[19].clone();
    let (by, _, _) = ko_shooter(&high).expect("a K.O.");
    high.balls[by].y = 100.0;
    let of_42 = |a: &str, b: &str, balls: u8, seed: u64| {
        let [a, b] = [a, b].map(|fighter| kit(fighter).expect(fighter));
        play(a, b, balls, 42.0 * 240.0 / 61.0, seed)
    };
    let fourth = of_42("VIOLA", "BASS GUITAR", 1, 11780);
    let after = of_42("FLUGELHORN", "CELLO", 3, 16802);
    for (m, bars, beat) in [(high, 40, 3.0), (fourth, 42, 4.0), (after, 42, 4.5)] {
        let (_, t_ko, _) = ko_shooter(&m).expect("a K.O.");
        let on = 1.0 + 4.0 * (t_ko / m.clock.bar - f64::from(bars - 2));
        assert!(
            m.clock.bars == bars && (on - beat).abs() < 1e-6,
            "{}: the K.O. on beat {on} of the bar before the last",
            name(&m)
        );
        for request in [false, true] {
            let photo = check_photo(&m, request).unwrap_or_else(|| panic!("{}: no photo", name(&m)));
            assert!(
                beat < 4.0 || photo.deep <= 0.0,
                "{} (request: {request}): the ball goes {:.1} pixels into a panel",
                name(&m),
                photo.deep
            );
        }
    }
}

/// How wide the dark edge is that the kit draws round the glass of a ball `r` pixels round: 1.3 pixels, and half that
/// round a ball under 16, which it draws at twice its size.
fn edge_of(r: f64) -> f64 {
    if r < 16.0 { 0.65 } else { 1.3 }
}

#[test]
fn a_ball_in_front_of_a_card_keeps_its_dark_edge() {
    // where the winner's ball crosses the photo's corner on the camera's way back, big and then small, and where the balls
    // flying off a requested fight's line-up card cross their sides' names, as big and as small: on the finished frame
    // the dark edge the kit drew round the ball is all there, on the card too; and where the photo is whole, nothing of
    // the page beyond that edge shows on it
    let frame = |pic: &BarPicture, t: f64| {
        let view = pic.camera(t);
        let super::Lit { img, balls, under, .. } = pic.lit(picture_time(pic.record(), t), Some(t), view);
        let (mut done, mut log) = (img.clone(), DrawLog::new());
        pic.screen(&mut done, &mut log, t, view, under.as_ref());
        (img, done, log, balls)
    };
    // how many pixels of the edge of the ball `b` lie on something the screen drew, all of them as the kit `drew` them
    let edge = |(drew, done, log): (&Rgb8, &Rgb8, &DrawLog), b: &super::ShownBall, what: &str| {
        let on: Vec<(usize, usize)> = ring_px(b.s, b.rp, b.rp + edge_of(b.rp))
            .filter(|&(x, y)| {
                let (x, y) = (x as i32, y as i32);
                (log.boxes.iter()).any(|b| (b.x0..b.x1).contains(&x) && (b.y0..b.y1).contains(&y))
            })
            .collect();
        let lost = on.iter().filter(|&&(x, y)| done.px(x, y) != drew.px(x, y)).count();
        assert_eq!(lost, 0, "{what}: of {} pixels of the ball's edge on the card", on.len());
        on.len()
    };
    let pic = picture_of(Arc::new(MATCHES[6].clone()), art(30));
    let (by, _, _) = ko_shooter(pic.record()).expect("the K.O.'s shooter");
    let (mut big, mut small) = (0, 0);
    for f in [1799, 1801, 1803, 1815, 1816, 1817] {
        let t = f64::from(f) / 30.0;
        let (drew, done, log, balls) = frame(&pic, t);
        let b = balls.iter().find(|b| b.ball == by).expect("the winner's ball");
        let on = edge((&drew, &done, &log), b, &format!("frame {f}"));
        *(if b.rp < 16.0 { &mut small } else { &mut big }) += on;
        if pic.screen.times.winner_card(t) >= 1.0 {
            // the photo alone, over a page of one colour
            let (alone, _) = screen_at(&pic, t);
            let page = (photo_panels(&log).iter())
                .flat_map(|&[x0, y0, x1, y1]| {
                    (y0..y1).flat_map(move |y| (x0..x1).map(move |x| (x as usize, y as usize)))
                })
                .filter(|&(x, y)| alone.px(x, y) == [200, 180, 150])
                .filter(|&(x, y)| dmath::hypot(x as f64 + 0.5 - b.s.0, y as f64 + 0.5 - b.s.1) > b.rp + edge_of(b.rp))
                .count();
            assert_eq!(
                page, 0,
                "frame {f}: pixels of the page round the ball's edge on the photo"
            );
        }
    }
    assert!(
        big > 100 && small > 5,
        "{big} and {small} pixels of the ball's edge on the photo"
    );
    // the same match as a requested fight, whose card has less room
    let pic = picture_of(Arc::new(MATCHES[6].clone()), request_art(30));
    for f in [36, 37] {
        let (drew, done, log, balls) = frame(&pic, f64::from(f) / 30.0);
        let on: usize = (balls.iter())
            .map(|b| edge((&drew, &done, &log), b, &format!("frame {f}")))
            .sum();
        assert!(
            on > 30,
            "frame {f}: {on} pixels of the flying balls' edges on the names"
        );
    }
}

#[test]
fn wins_reads_whole() {
    // on the photo of 1 and of 4 balls, with a request and without: every pixel of Boxing's big gold WINS!, 28 pixels
    // high, and of its dark edge under it is there, none of it under the photo's frame, the name or a ball
    for (k, request) in [(0, false), (3, true), (52, false), (13, true)] {
        let m = &MATCHES[k];
        let pic = picture_of(Arc::new(m.clone()), if request { request_art(30) } else { art(30) });
        let (from, until) = pic.screen.times.winner.expect("a winner photo");
        let (img, log) = screen_at(&pic, (from + until) / 2.0);
        let b = label_in(&log, "WINS!");
        // the letters alone, their top row on the first row of the box that holds gold
        let top = (b.y0..b.y1)
            .find(|&y| in_box(&img, [b.x0, y, b.x1, y + 1]).any(|c| near(c, skin::GOLD.map(f64::from), 2.0)))
            .unwrap_or_else(|| panic!("{}: no gold in WINS!", name(m)));
        let mut want = Img::filled(W, H, &[16, 20, 38]);
        let mid = f64::from(b.x0 + b.x1 - 2) / 2.0;
        big_text(
            &mut want,
            &mut DrawLog::new(),
            "WINS!",
            mid,
            f64::from(top) + 14.0,
            28.0,
            skin::GOLD,
            1.0,
        );
        let (mut gold, mut edge) = (0, 0);
        for (x, y) in (0..H * W).map(|i| (i % W, i / W)) {
            let (want, got) = (want.px(x, y), img.px(x, y));
            if want == skin::GOLD {
                assert_eq!(got, want, "{}: WINS! is cut at ({x}, {y})", name(m));
                gold += 1;
            } else if want == [16, 10, 26] {
                assert_eq!(got, want, "{}: WINS!'s edge is cut at ({x}, {y})", name(m));
                edge += 1;
            }
        }
        assert!(gold > 800 && edge > 600, "{}: {gold} gold, {edge} of its edge", name(m));
    }
}

#[test]
fn nothing_of_the_match_shows_through_the_photo() {
    // the photo at rest with a request's two small panels, over a black frame and over one as bright as any glow in
    // stripes: its panels are the same, pixel for pixel, so no glass, light, shadow or number under them shows
    let pic = picture_of(Arc::new(MATCHES[3].clone()), request_art(30));
    let (from, until) = pic.screen.times.winner.expect("a winner photo");
    let t = (from + until) / 2.0;
    let over = |bright: u8| {
        let (mut img, mut log) = (Img::filled(W, H, &[0, 0, 0]), DrawLog::new());
        for px in img.data.chunks_mut(3).step_by(2) {
            px.fill(bright);
        }
        pic.screen(&mut img, &mut log, t, pic.camera(t), None);
        (img, photo_panels(&log))
    };
    let ((dark, panels), (bright, _)) = (over(0), over(255));
    assert_eq!(panels.len(), 3, "{panels:?}");
    for b in panels {
        let through = in_box(&dark, b).zip(in_box(&bright, b)).filter(|(d, l)| d != l).count();
        assert_eq!(
            through, 0,
            "{through} pixels of the panel {b:?} show what lies under it"
        );
    }
}

/// The match `m` cut short in its turn `k`: its last bar is the turn's aim bar, or the `bar`-th after it, and nothing
/// lands once its balls leave the page for the line-up card, as nothing does in a whole match.
pub(super) fn cut_short(m: &Match, k: usize, bar: u32) -> Match {
    let mut m = m.clone();
    m.clock.bars = (m.turns[k].t_aim / m.clock.bar).round() as u32 + bar + 1;
    let leaves = (f64::from(m.clock.bars) - 0.25) * m.clock.bar;
    m.turns.truncate(k + 1);
    m.turns[k].hits.retain(|h| h.t < leaves);
    m.turns[k].status.retain(|st| st.t < leaves);
    (m.t_ko, m.ko_turn, m.winner) = (None, None, None);
    m
}

#[test]
fn the_returned_card_shows_nothing_of_the_match() {
    // the line-up card brought back in the middle of a turn, whatever the match is doing then (the match cut so its
    // last bar is the turn's aim bar, its shots on their way, or its hit bar, its hits still sparking): a shot, a pop,
    // a lights-out. Once the balls have flown home to it, its frames are the cover's, over the sheet and round it, and
    // from the first frame its sheet is whole no light of the match is left on it, nor the lights-out's dark
    let (dark, k_dark) = fast_lights_out();
    let (pops, k_pops) = (MATCHES.iter())
        .find_map(|m| {
            let k = (m.turns.iter()).position(|turn| turn.hits.iter().any(|h| h.popped && h.t > turn.t_one))?;
            Some((Arc::new(m.clone()), k))
        })
        .expect("a ball popped after the one");
    let mut lit = 0;
    for (m, k, bar) in [(dark, k_dark, 0), (pops.clone(), k_pops, 0), (pops, k_pops, 1)] {
        let m = cut_short(&m, k, bar);
        let pic = picture_of(Arc::new(m.clone()), art(30));
        let times = &pic.screen.times;
        let (home, end) = (
            times.leaves + 3.0 * m.clock.bar / 16.0,
            times.leaves + m.clock.bar / 4.0,
        );
        let what = format!("{}, turn {}", name(&m), m.turns[k].n);
        let world = |t: f64, card_t: Option<f64>| {
            let d = Draw {
                pic: &pic,
                p: picture_time(&m, t),
                view: pic.camera(t),
            };
            let w = World::new(&d, card_t);
            let mut glows = Vec::new();
            w.glows(&mut glows);
            let light = glows.iter().map(|g| g.inten).sum::<f64>()
                + (w.emitters.iter().chain(&w.heads)).flat_map(|e| e.rgb).sum::<f64>();
            (light, w.dim)
        };
        for t in frame_times(&pic, times.leaves, end).filter(|&t| times.sheet(t) >= 1.0) {
            let (light, dim) = world(t, None);
            lit += usize::from(light > 0.0) + usize::from(dim > 0.0);
            assert_eq!(
                world(t, Some(t)),
                (0.0, 0.0),
                "{what} at {t:.3}: the match's light on the card"
            );
        }
        let cover = pic.frame(0);
        for t in frame_times(&pic, home, end - 1e-3).take(2) {
            let img = pic.at(t).0;
            let off = (img.data.chunks(3).zip(cover.data.chunks(3)))
                .filter(|(a, b)| a != b)
                .count();
            assert_eq!(off, 0, "{what} at {t:.3}: {off} pixels are not the cover's");
        }
    }
    assert!(lit >= 10, "the match had {lit} lights on under the card");
}

#[test]
fn the_line_up_and_the_match_change_cleanly() {
    // both ways, at 30 and at 60 fps, 1 to 4 a side, with a request and without: no frame writes the line-up card's
    // words and the match's screen (or the winner photo) at once, nor the screen over the card's stamp while more than
    // a twentieth of its sheet shows, so nothing ghosts through the other; the stamp is in the draw log on every frame
    // that shows any of the sheet it is printed on, with the card's words and without, and on no other; and no panel or
    // word of the match lies on a ball flying between the card and the page
    for (k, request) in [(0, false), (13, true), (2, false), (3, true)] {
        for fps in [30, 60] {
            let a = if request { request_art(fps) } else { art(fps) };
            let pic = picture_of(Arc::new(MATCHES[k].clone()), a);
            let (m, times) = (pic.record(), &pic.screen.times);
            let beat = m.clock.bar / 4.0;
            let (mut cards, mut matches) = (0, 0);
            for t in (frame_times(&pic, times.landed - beat, times.landed + beat / 2.0)).chain(frame_times(
                &pic,
                times.leaves - beat,
                61.0,
            )) {
                let (_, log) = screen_at(&pic, t);
                let filed = |word: &str| log.boxes.iter().filter(|b| b.info == word).count();
                assert_eq!(
                    filed("BAR FIGHT"),
                    usize::from(times.sheet(t) > 0.0),
                    "{} at {t:.4} ({fps} fps): the stamps in the log, {:.3} of the card showing",
                    name(m),
                    times.sheet(t)
                );
                let card = filed("VS") > 0;
                let others: Vec<&Noted> = (log.boxes.iter()).filter(|b| b.kind == Kind::Panel).collect();
                assert!(
                    !card || others.is_empty(),
                    "{} at {t:.4} ({fps} fps): the card's words over {others:?}",
                    name(m)
                );
                assert!(
                    times.sheet(t) < 0.05 || others.is_empty(),
                    "{} at {t:.4} ({fps} fps): {others:?} over {:.2} of the card",
                    name(m),
                    times.sheet(t)
                );
                (cards, matches) = (cards + usize::from(card), matches + usize::from(!others.is_empty()));
                for row in &pic.screen.cards.lineup.rows {
                    let Some((c, r, _)) = pic.screen.cards.ball_at(&pic, row, t, pic.camera(t)) else {
                        continue;
                    };
                    for b in &others {
                        let off = off_box(c, hud::shaded([b.x0, b.y0, b.x1, b.y1]));
                        assert!(off > r, "{} at {t:.4}: {b:?} over ball {}", name(m), row.number);
                    }
                }
            }
            assert!(
                cards >= 6 && matches >= 6,
                "{}: {cards} frames of the card, {matches} of the match",
                name(m)
            );
        }
    }
}

#[test]
fn the_card_goes_and_comes_without_a_flash() {
    // at 30 and at 60 fps, over the card's going at the start and its coming back at the end: consecutive frames' mean
    // luma differ by at most 8, and under 25 % of the screen brightens by 20 levels or more from one frame to the next
    for fps in [30, 60] {
        let pic = picture_of(Arc::new(MATCHES[2].clone()), art(fps));
        let (m, times) = (pic.record(), &pic.screen.times);
        let e = m.clock.bar / 8.0;
        for (from, to) in [
            (times.landed - e, times.landed + 0.07),
            (times.leaves - 0.04, times.leaves + e),
        ] {
            let shown: Vec<(f64, Rgb8)> = frame_times(&pic, from - 0.04, to).map(|t| (t, pic.at(t).0)).collect();
            assert!(shown.len() >= 8, "{} frames", shown.len());
            for w in shown.windows(2) {
                let [(_, before), (t, now)] = [&w[0], &w[1]];
                let up = (before.data.chunks(3).zip(now.data.chunks(3)))
                    .filter(|(a, b)| luma(b) - luma(a) >= 20.0)
                    .count() as f64
                    / (W * H) as f64;
                let step = (mean_luma(now) - mean_luma(before)).abs();
                assert!(
                    up < 0.25 && step <= 8.0,
                    "{} at {t:.3} ({fps} fps): {up:.3} of the screen brightens, the mean by {step:.1}",
                    name(m)
                );
            }
        }
    }
}

#[test]
fn the_longest_names_fit_on_both_cards() {
    // the two longest names, 1 to 4 a side, with no request and with the longest handle and comment a request may have:
    // on the cover and on the winner photo every word is there whole (none cut), inside the safe zone, on no other word
    // (their outlines count) and, on the cover, on no ball; there each name is on two lines as big as a short name's
    let names = ["SUB-CONTRABASS SAX", "CONTRABASS CLARINET"];
    let [a, b] = names.map(|fighter| kit(fighter).expect(fighter));
    let handle = "@ABCDEFGHIJKLMNOPQRSTUVWXYZ_123";
    let mut photos = 0;
    for balls in 1..=4 {
        let m = (1..400)
            .map(|seed| play(a, b, balls, 126.0, seed))
            .find(|m| m.t_ko.is_some_and(|t| t < 53.0))
            .expect("a K.O.");
        for request in [false, true] {
            let mut art = BarArt {
                names: names.map(String::from),
                ..art(30)
            };
            if request {
                let opening = bf_core::fightfile::Opening {
                    together: true,
                    question: true,
                    requested_by: vec![handle.to_string()],
                    comment: "the lowest sax there is against the lowest clarinet, who can go down further, my whole \
                              section wants to know"
                        .to_string(),
                    pick: Some(names[balls as usize % 2].to_string()),
                    count: 12,
                    teams: None,
                    records: None,
                };
                let colors = art.colors.map(|c| c.map(f64::from));
                art.request = Some(super::RequestArt::new(&opening, &art.names, colors));
            }
            let pic = picture_of(Arc::new(m.clone()), art);
            let clear = |log: &DrawLog, what: &str| {
                let words: Vec<&Noted> = log.boxes.iter().filter(|b| b.kind == Kind::Label).collect();
                for (j, p) in words.iter().enumerate() {
                    assert_eq!(safe_overshoot(p.x0, p.y0, p.x1, p.y1), 0, "{what}: {p:?}");
                    for q in &words[j + 1..] {
                        assert!(
                            p.x1 < q.x0 || q.x1 < p.x0 || p.y1 < q.y0 || q.y1 < p.y0,
                            "{what}: {p:?} on {q:?}"
                        );
                    }
                }
            };
            let what = format!("{balls} a side{}", if request { ", a request" } else { "" });
            let (_, log) = screen_at(&pic, 0.0);
            clear(&log, &format!("the cover, {what}"));
            for name in names {
                let b = label_in(&log, name);
                assert!(b.y1 - b.y0 >= 28, "{what}: {name} stands {} rows high", b.y1 - b.y0);
                for row in &pic.screen.cards.lineup.rows {
                    let off = off_box(row.at, [b.x0 - 1, b.y0 - 1, b.x1 + 1, b.y1 + 2]);
                    assert!(off > f64::from(row.r), "{what}: {name} over ball {}", row.number);
                }
            }
            let Some((from, until)) = pic.screen.times.winner else {
                continue;
            };
            let (_, log) = screen_at(&pic, (from + until) / 2.0);
            clear(&log, &format!("the photo, {what}"));
            label_in(&log, names[m.winner.expect("a winner").index()]);
            if request {
                let said = log.boxes.iter().any(|b| b.info.ends_with(handle));
                assert!(said, "{what}: the answer names no one");
            }
            photos += 1;
        }
    }
    assert!(photos >= 6, "{photos} photos");
}

#[test]
fn dark_pale_and_grey_sides_read_on_both_cards() {
    // near-black against pale yellow, and grey against near-white, the darkest and the palest colours there are: on the
    // cover each name's letters are 100 levels of luma or brighter against a dark outline, at 60 levels under them; on
    // the photo the winner's name too, and its band and its photo show its colour's light
    for colors in [[[34, 32, 40], [248, 240, 144]], [[128, 128, 140], [222, 232, 246]]] {
        for flip in [false, true] {
            let colors = if flip { [colors[1], colors[0]] } else { colors };
            let art = BarArt {
                colors,
                sprites: colors.map(super::BallSprites::plain),
                ..art(30)
            };
            let pic = picture_of(Arc::new(MATCHES[2].clone()), art);
            let reads = |img: &Rgb8, log: &DrawLog, word: &str| {
                let b = label_in(log, word);
                let on = [b.x0 - 1, b.y0 - 1, b.x1 + 1, b.y1 + 2];
                let light = in_box(img, on).filter(|c| luma(c) >= 100.0).count();
                let dark = in_box(img, on).filter(|c| *c == OUTLINE).count();
                assert!(
                    light > 60 && dark > 100,
                    "{colors:?}: {word}: {light} light, {dark} dark"
                );
            };
            let (img, log) = pic.frame_logged(0);
            for word in ["FLUTE", "CLARINET"] {
                reads(&img, &log, word);
            }
            let (from, until) = pic.screen.times.winner.expect("a winner photo");
            let (img, log) = screen_at(&pic, (from + until) / 2.0);
            let s = pic.record().winner.expect("a winner").index();
            reads(&img, &log, ["FLUTE", "CLARINET"][s]);
            let panel = photo_panels(&log)[0];
            let band = in_box(&img, [panel[0] + 4, panel[1] + 1, panel[2] - 4, panel[1] + 5]);
            let band: Vec<f64> = band.map(luma).collect();
            assert!(mean(&band) >= 90.0, "{colors:?}: the band is {:.1}", mean(&band));
        }
    }
}
