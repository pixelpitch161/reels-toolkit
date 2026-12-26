//! Unit tests of the bold card: its timeline, that it is a function of the time and the seed, and the shatter.
//! How it looks is judged by eye (the stills in the pull request), not pinned by reference frames.

use std::collections::BTreeMap;

use bf_core::fightfile::{Middle, PictureSeeds};
use bf_core::grid::Grid;

use super::super::layout::{Layout, OPEN_PX};
use super::super::tests::{card, grey};
use super::super::words::{stamp_words, word_masks_at};
use super::super::{CardLook, Look, TitleCard};
use super::{DIM, Landing, SHATTER_S, bytes, cover_frame, dimmed, door_offset, shards, shatter};
use crate::config::{H, W, safe_overshoot};
use crate::img::{Img, Rgb8, RgbF};
use crate::sprite::Mesh;
use crate::ui::DrawLog;

const LANDING: [Landing; 2] = [
    Landing {
        at: (120.0, 400.0),
        r: 14.0,
    },
    Landing {
        at: (240.0, 380.0),
        r: 13.0,
    },
];

fn bold(bpm: f64, landing: Option<[Landing; 2]>) -> TitleCard {
    card("FLUTE", "TROMBONE", bpm, Some("BALLFIGHT")).into_bold(271, landing)
}

fn frame(c: &TitleCard, t: f64) -> Rgb8 {
    let mut img = grey();
    c.draw(&mut img, t);
    img
}

#[test]
fn a_card_is_classic_until_made_bold() {
    let classic = card("FLUTE", "TROMBONE", 132.0, None);
    assert!(!classic.is_bold());
    assert!(!classic.hides_fighters(0.0));
    let before = frame(&classic, 0.7);
    let b = classic.clone().into_bold(271, None);
    assert!(b.is_bold());
    // making a copy bold leaves the classic card what it was, and the bold card is another picture
    assert_eq!(frame(&classic, 0.7), before);
    assert_ne!(frame(&b, 0.7), before);
}

#[test]
fn the_bold_card_covers_the_hud_until_the_shatter() {
    for bpm in [96.0, 132.0, 200.0] {
        let c = bold(bpm, Some(LANDING));
        let g = Grid::new(bpm);
        let fps = f64::from(g.fps);
        let mut f = 0;
        while (f as f64) / fps < g.t_doors.0 {
            assert_eq!(c.door_offset(f as f64 / fps), 0.0, "{bpm} BPM, frame {f}");
            f += 1;
        }
        assert!(c.door_offset(g.t_doors.0 + 0.01) > 0.0);
        assert_eq!(c.door_offset(g.t_doors.0 + SHATTER_S), OPEN_PX);
        assert_eq!(c.door_offset(g.dur / 2.0), OPEN_PX);
        assert_eq!(door_offset(&g, g.dur - g.t_close), OPEN_PX);
        // whole again on the last frame, where the HUD is hidden as under the classic card
        assert_eq!(c.door_offset((g.nf - 1) as f64 / fps), 0.0);
    }
}

#[test]
fn the_bold_cover_is_before_beat_four() {
    for bpm in [96.0, 132.0, 200.0] {
        let c = bold(bpm, None);
        let g = Grid::new(bpm);
        let t = c.cover_frame() as f64 / f64::from(g.fps);
        assert_eq!(c.cover_frame(), cover_frame(&g));
        assert!(t < 3.0 * g.beat, "{bpm} BPM: the cover is before the lunge");
        assert!(t > g.title[2], "{bpm} BPM: the right name is up");
        for j in 0..3 {
            assert!(c.word_state(t, j).is_some(), "{bpm} BPM, word {j}");
        }
        for side in 0..2 {
            assert!(c.bold_ball(side, t).is_some(), "{bpm} BPM, ball {side}");
        }
    }
}

#[test]
fn fighters_hide_only_with_a_landing_and_only_before_bar_one() {
    let g = Grid::new(132.0);
    let with = bold(132.0, Some(LANDING));
    assert!(with.hides_fighters(0.0));
    assert!(with.hides_fighters(g.bar - 0.001));
    assert!(!with.hides_fighters(g.bar));
    assert!(!with.hides_fighters(g.dur - 0.01));
    let without = bold(132.0, None);
    assert!(!without.hides_fighters(0.0));
}

#[test]
fn the_bold_card_is_deterministic_and_thread_safe() {
    let c = bold(132.0, Some(LANDING));
    let g = Grid::new(132.0);
    let times = [
        0.0,
        0.1,
        g.title[1] + 0.03,
        g.title[2] + 0.2,
        g.t_doors.0 + 0.1,
        g.bar + 0.1,
        g.dur - 0.2,
    ];
    let once: Vec<Rgb8> = times.iter().map(|&t| frame(&c, t)).collect();
    let again: Vec<Rgb8> = std::thread::scope(|s| {
        let hands: Vec<_> = times
            .iter()
            .map(|&t| {
                let c = &c;
                s.spawn(move || frame(c, t))
            })
            .collect();
        hands.into_iter().map(|h| h.join().expect("a frame")).collect()
    });
    assert_eq!(once, again);
    // and a card built again from the same seed is the same card
    let twin = bold(132.0, Some(LANDING));
    assert_eq!(frame(&twin, g.t_doors.0 + 0.1), once[4]);
}

#[test]
fn a_ball_is_absent_before_its_name() {
    let c = bold(132.0, None);
    let g = Grid::new(132.0);
    assert!(c.bold_ball(1, g.title[2] - 0.001).is_none());
    // the left ball starts off the frame and is on its spot 0.18 s later
    let (x, y, r) = c.bold_ball(0, 0.0).expect("the left ball");
    assert!(x + r < 0.0 || y + r < 0.0);
    let b = c.layout().balls[0];
    let (x, _, _) = c.bold_ball(0, 0.18).expect("the left ball");
    assert_eq!(x, b.cx);
    // on beat 4 both lunge towards each other
    let t = 3.0 * g.beat + 0.13;
    let (l, _, _) = c.bold_ball(0, t).expect("left");
    let (r, _, _) = c.bold_ball(1, t).expect("right");
    assert!(l > b.cx + 15.0 && r < c.layout().balls[1].cx - 15.0);
}

#[test]
fn the_panels_move() {
    let c = bold(132.0, None);
    let (a, b) = (c.live_panel(0, 0.4, false), c.live_panel(0, 0.9, false));
    assert_ne!(a, b);
    // the divider's bright edge stays where it is
    let side = super::super::layout::side();
    let mut edge = 0;
    for y in 0..H {
        for x in 0..W {
            if side.px(x, y)[0].abs() < 2.2 {
                assert_eq!(a.px(x, y), c.panels[0].px(x, y));
                edge += 1;
            }
        }
    }
    assert!(edge > 300);
    // lights only ever add
    let lit = c.live_panel(0, 0.4, true);
    assert!(lit.data.iter().zip(&a.data).all(|(l, d)| l >= d));
    assert!(lit.data.iter().zip(&a.data).any(|(l, d)| l > d));
}

#[test]
fn the_bold_card_draws_at_every_tempo() {
    for bpm in [96.0, 132.0, 200.0] {
        let c = bold(bpm, Some(LANDING));
        let g = Grid::new(bpm);
        let fps = f64::from(g.fps);
        let mut log = DrawLog::new();
        let n = ((g.bar + 0.4) * fps) as usize;
        for f in (0..n).step_by(3).chain(g.nf - 12..g.nf) {
            let mut img = grey();
            c.draw_logged(&mut img, &mut log, f as f64 / fps);
        }
        // the settled words are filed for the safe-zone note, as on the classic card
        assert!(!log.boxes.is_empty(), "{bpm} BPM");
    }
}

struct Plain;
impl Look for Plain {}

#[test]
fn two_line_names_and_moved_balls_draw() {
    let seeds = PictureSeeds {
        shard_seed: 9,
        fx_seed: None,
        title_lines: BTreeMap::from([(
            "BASS CLARINET".to_string(),
            ("BASS".to_string(), "CLARINET".to_string()),
        )]),
        title_balls: Some([[70.0, 250.0, 50.0], [290.0, 380.0, 50.0]]),
        middle: None,
        effects: "bold".into(),
        hit_fx: true,
        designs: [0; 2],
        venue: "original".into(),
        venue_mood: "purple".into(),
        number_size: 1.0,
        opening: None,
    };
    let lay = Layout::new("BASS CLARINET", "EUPHONIUM", &seeds).expect("a layout");
    let mesh = Mesh { faces: Vec::new() };
    let looks = [0, 1].map(|_| CardLook {
        look: &Plain,
        mesh: &mesh,
        yaw: 0.0,
        roll: 0.0,
    });
    let s = super::super::tests::show("BASS CLARINET", "EUPHONIUM", 132.0);
    let c = TitleCard::with_layout(&s, [[200.0; 3]; 2], [[90.0; 3]; 2], looks, None, lay)
        .expect("a card")
        .into_bold(seeds.shard_seed, Some(LANDING));
    let g = &s.grid;
    for t in [0.05, g.title[2] + 0.1, g.t_doors.0 + 0.2, g.bar - 0.02, g.dur - 0.05] {
        assert_ne!(frame(&c, t), grey(), "t = {t}");
    }
    assert_eq!(c.bold_ball(0, 1.0).expect("the left ball").0, 70.0);
}

/// The card's words are filed for the safe-zone check where they stand. REMATCH is as big as fits, so it would stick
/// out while it lands and while it swells on beat 4: that is no place it stands in.
#[test]
fn a_word_is_filed_only_at_its_own_size() {
    let seeds = PictureSeeds {
        shard_seed: 9,
        fx_seed: None,
        title_lines: BTreeMap::new(),
        title_balls: None,
        middle: Some(("REMATCH".to_string(), Middle::Divider)),
        effects: "bold".into(),
        hit_fx: true,
        designs: [0; 2],
        venue: "original".into(),
        venue_mood: "purple".into(),
        number_size: 1.0,
        opening: None,
    };
    let pairs = [
        ("TRUMPET", "BARITONE HORN", 96.0),
        ("OBOE", "TUBA", 132.0),
        ("SUB-CONTRABASS SAX", "SOPRILLO SAX", 200.0),
        ("CELLO", "BASS CLARINET", 144.0),
    ];
    for (left, right, bpm) in pairs {
        let lay = Layout::new(left, right, &seeds).expect("a layout");
        let mesh = Mesh { faces: Vec::new() };
        let looks = [0, 1].map(|_| CardLook {
            look: &Plain,
            mesh: &mesh,
            yaw: 0.0,
            roll: 0.0,
        });
        let s = super::super::tests::show(left, right, bpm);
        let c = TitleCard::with_layout(&s, [[200.0; 3]; 2], [[90.0; 3]; 2], looks, None, lay)
            .expect("a card")
            .into_bold(seeds.shard_seed, None);
        let g = &s.grid;
        let mut seen = std::collections::BTreeSet::new();
        for f in 0..(g.t_doors.0 * f64::from(g.fps)) as usize {
            let mut log = DrawLog::new();
            c.draw_logged(&mut grey(), &mut log, f as f64 / f64::from(g.fps));
            for b in &log.boxes {
                let over = safe_overshoot(b.x0, b.y0, b.x1, b.y1);
                assert_eq!(over, 0, "{left} vs {right}, frame {f}: {b:?}");
                seen.insert(b.info.clone());
            }
        }
        // (a name on two lines is two captions)
        assert!(
            seen.contains("REMATCH") && seen.len() >= 3,
            "{left} vs {right}: {seen:?}"
        );
    }
}

/// A turned word has ink on every side of its letters. (The kit's outline, which the classic card keeps, sits 5 pixels
/// too far right and down: none on the letters' top left, and their bottom right drowned in it.)
#[test]
fn a_turned_words_outline_is_even() {
    let (cx, cy, scale, ang) = (186.0, 315.0, 8, 39.8);
    let gold = [255.0, 226.0, 110.0];
    let s = stamp_words(W, H, &[("REMATCH", cx, cy)], scale, 1.0, gold, 1.0, ang, true);
    let masks = word_masks_at("REMATCH", scale, 1.0, ang);
    let r = (masks.outline.w - masks.fill.w) as i32 / 2;
    assert_eq!(r, 5);
    let (x0, y0) = (cx as i32 - masks.fill.w as i32 / 2, cy as i32 - masks.fill.h as i32 / 2);
    let drawn = |x: i32, y: i32| {
        let (x, y) = (x - s.layer.x as i32, y - s.layer.y as i32);
        (0..s.layer.w as i32).contains(&x)
            && (0..s.layer.h as i32).contains(&y)
            && s.layer.alpha[y as usize * s.layer.w + x as usize] > 0.0
    };
    for y in 0..masks.fill.h {
        for x in (0..masks.fill.w).filter(|x| masks.fill.data[y * masks.fill.w + x] != 0) {
            let (x, y) = (x0 + x as i32, y0 + y as i32);
            for (dx, dy) in [(-r, 0), (r, 0), (0, -r), (0, r)] {
                assert!(drawn(x + dx, y + dy), "no ink {dx}, {dy} from the letters at {x}, {y}");
            }
        }
    }
}

// ---------------------------------------------------------------- the shatter
#[test]
fn the_shards_follow_the_seed() {
    let a = shards(271);
    assert_eq!(a.len(), 56);
    assert_eq!(a, shards(271));
    assert_ne!(a, shards(272));
    // together they are the frame
    let area: f64 = a
        .iter()
        .map(|s| {
            let t = s.tri;
            ((t[1].0 - t[0].0) * (t[2].1 - t[0].1) - (t[1].1 - t[0].1) * (t[2].0 - t[0].0)).abs() / 2.0
        })
        .sum();
    assert!((area - (W * H) as f64).abs() < 1e-6, "{area}");
}

/// A picture with no two neighbours alike.
fn noise() -> Rgb8 {
    let mut pic: Rgb8 = Img::new(W, H, 3);
    for y in 0..H {
        for x in 0..W {
            pic.px_mut(x, y)
                .copy_from_slice(&[(x * 7 + y * 3) as u8, (x + y * 11) as u8, (x * 5) as u8 ^ y as u8]);
        }
    }
    pic
}

#[test]
fn whole_shards_are_the_picture() {
    let pic = noise();
    for seed in [1, 271, 99_999] {
        let mut out: RgbF = Img::new(W, H, 3);
        shatter(&mut out, &pic, &shards(seed), |_| 0.0, 520.0);
        assert_eq!(bytes(&out), pic, "seed {seed}");
        // not yet started is the same as lying still
        let mut out: RgbF = Img::new(W, H, 3);
        shatter(&mut out, &pic, &shards(seed), |s| -s.delay, 520.0);
        assert_eq!(bytes(&out), pic, "seed {seed}");
    }
    // flown, nothing is left
    let mut out: RgbF = Img::new(W, H, 3);
    shatter(&mut out, &pic, &shards(271), |_| 1.0, 520.0);
    assert!(out.data.iter().all(|&v| v == 0.0));
    // on the way, pieces have left their places
    let mut out: RgbF = Img::new(W, H, 3);
    shatter(&mut out, &pic, &shards(271), |_| 0.5, 520.0);
    assert_ne!(bytes(&out), pic);
}

#[test]
fn the_shards_are_gone_when_the_shatter_is_over() {
    let c = bold(132.0, None);
    let g = Grid::new(132.0);
    // the first frame of the shatter is still nearly the whole card
    assert_ne!(frame(&c, g.t_doors.0), grey());
    assert_eq!(frame(&c, g.t_doors.0 + SHATTER_S), grey());
    assert_eq!(frame(&c, g.dur / 2.0), grey());
    // with a landing the balls are still in the air, and nothing is left after the dust
    let c = bold(132.0, Some(LANDING));
    assert_ne!(frame(&c, g.bar - 0.05), grey());
    assert_eq!(frame(&c, g.bar + 0.31), grey());
}

#[test]
fn the_last_frame_is_the_whole_card() {
    let c = bold(132.0, Some(LANDING));
    let g = Grid::new(132.0);
    let t = (g.nf - 1) as f64 / f64::from(g.fps);
    let b = c.bold().expect("a bold card");
    let whole = bytes(&c.bold_picture(271, dimmed(&grey(), DIM), t, false, &mut DrawLog::new()));
    assert_eq!(frame(&c, t), whole);
    // the left name's ghost is on it, and no ball
    assert!(c.word_state(t, 0).is_some());
    assert_ne!(whole, b.bare);
    // a moment into the closing the shards are still apart: the ring shows between them
    let early = frame(&c, g.dur - g.t_close + 0.02);
    assert_ne!(early, whole);
    assert!(
        early
            .data
            .chunks(3)
            .filter(|p| p[0] > 100 && p[0] == p[1] && p[1] == p[2])
            .count()
            > 1000
    );
}

#[test]
fn the_balls_fall_to_their_landings() {
    let c = bold(132.0, Some(LANDING));
    let g = Grid::new(132.0);
    for (side, land) in LANDING.into_iter().enumerate() {
        let start = c.bold_ball(side, g.t_doors.0).expect("the card's ball");
        // it leaves from the card's ball, a little further out and bigger: the camera is zoomed in
        let left = c.falling_ball(side, land, g.t_doors.0).expect("leaving");
        assert!((left.0 - start.0).abs() < 8.0 && (left.1 - start.1).abs() < 8.0);
        assert!(left.2 > start.2 && left.2 < start.2 * 1.06);
        let (x, y, r) = c.falling_ball(side, land, g.bar).expect("landed");
        assert!((x - land.at.0).abs() < 1e-9 && (y - land.at.1).abs() < 1e-9);
        assert!((r - land.r).abs() < 1e-9);
        // one frame before, it is within a few pixels and a ball is drawn there
        let t = g.bar - 1.0 / f64::from(g.fps);
        let (x, y, _) = c.falling_ball(side, land, t).expect("falling");
        assert!((x - land.at.0).abs() < 25.0 && (y - land.at.1).abs() < 40.0);
        let img = frame(&c, t);
        assert_ne!(img.px(x.round() as usize, y.round() as usize), &[128, 128, 128]);
    }
}

// ---------------------------------------------------------------- the opening's hooks (2026-12-09)
fn hooks(o: bf_core::fightfile::Opening) -> crate::bold::opening::OpeningFx {
    let names = ["FLUTE".to_string(), "TROMBONE".to_string()];
    crate::bold::opening::OpeningFx::new(&o, &names, [[222.0, 232.0, 246.0], [120.0, 240.0, 184.0]])
}

#[test]
fn an_opening_with_nothing_on_changes_no_frame() {
    let plain = bold(132.0, None);
    let off = card("FLUTE", "TROMBONE", 132.0, Some("BALLFIGHT"))
        .with_opening(hooks(bf_core::fightfile::Opening::default()))
        .into_bold(271, None);
    for t in [0.0, 0.3, 0.7, 1.2, 1.6, 1.9, 60.9] {
        assert_eq!(frame(&off, t), frame(&plain, t), "at {t} s");
    }
}

#[test]
fn together_moves_vs_to_beat_three() {
    let o = bf_core::fightfile::Opening {
        together: true,
        ..Default::default()
    };
    let c = card("FLUTE", "TROMBONE", 132.0, None)
        .with_opening(hooks(o))
        .into_bold(271, None);
    let beat = Grid::new(132.0).beat;
    assert!(c.word_state(0.0, 0).is_some(), "the left name on frame 0");
    assert!(
        c.word_state(0.05, 2).is_none() && c.word_state(0.11, 2).is_some(),
        "the right name a tenth later"
    );
    assert!(c.word_state(beat + 0.01, 1).is_none(), "no VS on beat 2");
    assert!(c.word_state(2.0 * beat, 1).is_some(), "VS on beat 3");
}

#[test]
fn the_blocks_and_the_bubble_are_on_the_card_and_in_the_glass() {
    let base = bf_core::fightfile::Opening {
        together: true,
        ..Default::default()
    };
    let full = bf_core::fightfile::Opening {
        requested_by: vec!["@bandkid_22".into()],
        comment: "flute vs trombone!!".into(),
        teams: Some(["WOODWINDS".into(), "BRASS".into()]),
        records: Some(vec![[4, 4], [7, 2]]),
        ..base.clone()
    };
    let make = |o| {
        card("FLUTE", "TROMBONE", 132.0, None)
            .with_opening(hooks(o))
            .into_bold(271, None)
    };
    let (a, b) = (make(base), make(full));
    let g = Grid::new(132.0);
    // beat 1: only the bubble differs, in the middle of the card
    let (fa, fb) = (frame(&a, 0.3), frame(&b, 0.3));
    let differs = |fa: &Rgb8, fb: &Rgb8, x: usize, y: usize| fa.px(x, y) != fb.px(x, y);
    assert!(differs(&fa, &fb, 100, 300), "the bubble");
    assert!(
        !differs(&fa, &fb, 300, 180) && !differs(&fa, &fb, 60, 400),
        "no block before beat 2"
    );
    // after beat 2 the blocks are up; VS has landed on the bubble, which is still there beside it
    let t = 2.0 * g.beat + 0.4;
    let (fa, fb) = (frame(&a, t), frame(&b, t));
    assert!(
        (184..336).any(|x| differs(&fa, &fb, x, 180)),
        "the left fighter's block"
    );
    assert!(
        (24..176).any(|x| differs(&fa, &fb, x, 400)),
        "the right fighter's block"
    );
    assert!(
        (40..110).any(|x| differs(&fa, &fb, x, 300)),
        "the bubble's left end, beside VS"
    );
    assert!(
        (150..210).any(|x| !differs(&fa, &fb, x, 300)),
        "VS is on top of its middle"
    );
    // the glass that breaks carries them: just after the break the two frames still differ
    let t = g.t_doors.0 + 0.05;
    assert_ne!(frame(&a, t), frame(&b, t));
    // and the card that comes back at the end has none of it
    assert_eq!(frame(&a, g.dur - 0.05), frame(&b, g.dur - 0.05));
}
