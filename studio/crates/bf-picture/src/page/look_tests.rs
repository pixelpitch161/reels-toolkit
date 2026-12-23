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

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use bf_barfight::kit::{Form, Trick, kit};
use bf_barfight::page::{BALL_R, CoverPiece, PAGE_H, PAGE_W, PieceKind};
use bf_barfight::time::Clock;
use bf_barfight::world::StatusKind;
use bf_barfight::{Match, Play, Side, Status, Turn, flight};
use bf_core::dmath;
use bf_core::fightfile::BarSettings;

use super::balls::{self, FROST, GLOW, SINK, drawn_r};
use super::bites::Bites;
use super::camera::{WHOLE, Z_KO, to_page, to_screen};
use super::hud;
use super::lit::{BURN, Emitter, HB, World, lifted};
use super::looks::{Pose, light_posed};
use super::relief::Relief;
use super::shatter::{self, shatters};
use super::shots::{form_of, head_px, trick_of};
use super::specials::{self, Fall, sights};
use super::tests::{MATCHES, TEMPOS, art, luma, name, on_every_core, picture_of, play, play_with, printed};
use super::{
    BarArt, BarPicture, Draw, MOOD, MOOD_A, MOOD_B, Mood, ShotLook, cam_at, paper, picture_time, shot_look, shot_pos,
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

/// The median luma of the screen pixels of `img` whose middles lie on the page's rectangle through `view`, below row 190.
fn page_stats(img: &Rgb8, view: (f64, f64, f64)) -> f64 {
    let mut lumas = Vec::new();
    for y in 190..H {
        for x in 0..W {
            let (px, py) = to_page(view, x as f64 + 0.5, y as f64 + 0.5);
            if (0.0..PAGE_W).contains(&px) && (0.0..PAGE_H).contains(&py) {
                let c = img.px(x, y);
                lumas.push(luma(c));
            }
        }
    }
    assert!(lumas.len() > 1000, "{} pixels of the page below row 190", lumas.len());
    lumas.sort_by(f64::total_cmp);
    lumas[lumas.len() / 2]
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
                dmath::hypot(shown.s.0 - sx, shown.s.1 - sy) <= 1.5 && (shown.rp - rp).abs() <= 0.5,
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

/// The luma of the pixel (`x`, `y`) of `a`.
fn luma_f(a: &Img<f32>, x: usize, y: usize) -> f64 {
    let c = a.px(x, y);
    0.299 * f64::from(c[0]) + 0.587 * f64::from(c[1]) + 0.114 * f64::from(c[2])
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
    let median = |(t, img): &(f64, Rgb8)| page_stats(img, pic.camera(*t));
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
