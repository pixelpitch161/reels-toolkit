//! The page's tests: the follow cam's rules and the hit stop on real matches (every kit, 1 to 4 a side, 24 to 44 bars,
//! played with their traces), the shot's head, and the picture's frames.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};

use bf_barfight::kit::{Form, KITS, Kit, kit};
use bf_barfight::page::{BALL_R, PAGE_H, PAGE_W, PieceKind};
use bf_barfight::{Match, Play, Setup, Side, Turn, run};
use bf_core::fightfile::BarSettings;
use bf_core::turns::Clock;

use super::camera::{WHOLE, Z_KO, landing, lands, to_page, to_screen};
use super::*;
use crate::boxlook::BallArt;
use crate::boxlook::text::PANEL_EDGE;
use crate::config::{FPS, H, NF, SAFE, W};
use crate::look::DefaultLook;
use crate::sprite::{Face, Mesh};
use crate::ui::{Kind, Noted};

/// The tempos the sample is played at: 24, 26, 30, 32, 36, 40 and 44 bars (never 25, which has no K.O. turn).
pub(super) const TEMPOS: [f64; 7] = [96.0, 104.0, 118.0, 126.0, 140.0, 156.0, 172.0];

/// Matches the sample adds by hand (side A, side B, balls a side, tempo, seed), for what the rest may miss.
const EXTRA: [(&str, &str, u8, f64, u64); 10] = [
    // a K.O. at the aim (a trap goes off), chains, a special on every ball
    ("PIANO", "ALTO SAX", 3, 140.0, 1026),
    // a K.O. at the aim, at 24 bars
    ("BASS DRUM", "BARITONE HORN", 1, 96.0, 1252),
    // beams, a swarm, every ball, a K.O. at the aim
    ("SUB-CONTRABASS SAX", "BASS TRUMPET", 1, 126.0, 1009),
    // chains, a fan, a wave, every ball, the K.O. on the one's eighth after
    ("ACOUSTIC", "ALTO SAX", 4, 104.0, 1099),
    // lost turns, then a K.O.
    ("CLARINET", "BAGPIPES", 1, 172.0, 1160),
    // the K.O. on the hit bar's fifth eighth
    ("CELLO", "ALTO SAX", 3, 156.0, 1110),
    ("BASSOON", "SYNTH", 4, 140.0, 1005),
    // tricks and a crash
    ("SOPRILLO SAX", "DRUMS", 1, 104.0, 1036),
    // a giant's crack over a bitten note, and marks under cover written later
    ("CONTRABASS CLARINET", "BASS CLARINET", 3, 126.0, 1008),
    // the Voice, the 50th kit: its shot and all three of its specials, MIC DROP the K.O.
    ("VOICE", "TRUMPET", 3, 118.0, 1034),
];

/// How many kits the sample pairs by its rule, the table's first ones. A kit that came later has its own match in
/// [`EXTRA`], so no other match's place in the sample, which tests name, ever moves.
const PAIRED: usize = 49;

/// The sample: each of the first [`PAIRED`] kits against another of them, 1 to 4 a side round the tempos, then
/// [`EXTRA`].
pub(super) static MATCHES: LazyLock<Vec<Match>> = LazyLock::new(|| {
    let paired = (0..PAIRED).map(|i| {
        let (balls, bpm) = ((i % 4) as u8 + 1, TEMPOS[i % TEMPOS.len()]);
        play(&KITS[i], &KITS[(7 * i + 11) % PAIRED], balls, bpm, 1000 + i as u64)
    });
    let extra =
        (EXTRA.iter()).map(|&(a, b, balls, bpm, seed)| play(kit(a).expect(a), kit(b).expect(b), balls, bpm, seed));
    paired.chain(extra).collect()
});

/// The match of `a` against `b`, `balls` a side, at `bpm`, from `seed`, its traces kept.
pub(super) fn play(a: &'static Kit, b: &'static Kit, balls: u8, bpm: f64, seed: u64) -> Match {
    let bar = BarSettings {
        balls,
        ..BarSettings::DEFAULT
    };
    play_with(a, b, bar, bpm, seed)
}

/// The match of `a` against `b` on the page `bar` sets (its balls a side, its cover and its mix), at `bpm`, from
/// `seed`, its traces kept: as [`play`] plays it.
pub(super) fn play_with(a: &'static Kit, b: &'static Kit, bar: BarSettings, bpm: f64, seed: u64) -> Match {
    let setup = Setup {
        names: [a.fighter.to_string(), b.fighter.to_string()],
        kits: [a, b],
        bar,
        clock: Clock::of_tempo(bpm),
        handicap: [1.0, 1.0],
        dmg_scale: 1.0,
        seed,
    };
    run(&setup, true)
}

/// The match's name, for messages.
pub(super) fn name(m: &Match) -> String {
    format!(
        "{} v {} ({} bars, seed {})",
        m.names[0], m.names[1], m.clock.bars, m.seed
    )
}

/// The ball whose hit popped the match's last ball (for a K.O. at the aim, the ball that left the damage), and the
/// K.O.'s time and turn.
pub(super) fn ko_shooter(m: &Match) -> Option<(usize, f64, &Turn)> {
    let (t_ko, n) = (m.t_ko?, m.ko_turn?);
    let turn = m.turns.iter().find(|turn| turn.n == n)?;
    let by = (turn.hits.iter().rev())
        .find(|h| h.popped && h.t == t_ko)
        .map(|h| h.by)
        .or(turn.ball)?;
    Some((by, t_ko, turn))
}

/// The turns of the match in which a ball shot (not a lost turn, nor a K.O. at the aim).
pub(super) fn turn_shots(m: &Match) -> impl Iterator<Item = &Turn> {
    (m.turns.iter()).filter(|turn| turn.ball.is_some() && turn.play != Play::Over)
}

/// The art the tests draw with: plain discs, in the mood a Bar Fight is drawn in.
pub(super) fn art(fps: u32) -> BarArt {
    BarArt {
        names: ["FLUTE".to_string(), "CLARINET".to_string()],
        colors: [[230, 60, 60], [60, 110, 230]],
        darks: [[120, 30, 30], [30, 55, 120]],
        sprites: [BallSprites::plain([230, 60, 60]), BallSprites::plain([60, 110, 230])],
        number_size: 1.0,
        request: None,
        opening: None,
        fps,
        mood: MOOD,
        shows: strike::Shows::NONE,
    }
}

/// The kit's ball art the tests draw with: Boxing's default look, a model of one face (a square facing the camera),
/// in [`art`]'s plain colours, side A's then side B's.
pub(super) fn test_balls() -> [BallArt; 2] {
    let a = art(30);
    [0, 1].map(|k| BallArt {
        look: Box::new(DefaultLook),
        mesh: Mesh {
            faces: vec![Face {
                p: vec![[-0.4, -0.4, 0.0], [0.4, -0.4, 0.0], [0.4, 0.4, 0.0], [-0.4, 0.4, 0.0]],
                n: [0.0, 0.0, 1.0],
                rgb: [230.0, 190.0, 60.0],
                two: true,
                emit: false,
                gid: 2,
                spec: 0.0,
            }],
        },
        color: a.colors[k],
        dark: a.darks[k],
        view: (0.0, 0.0, 0.0),
    })
}

/// The picture of the match `m` drawn with `art`, its balls the kit's [`test_balls`].
pub(super) fn picture_of(m: Arc<Match>, art: BarArt) -> BarPicture {
    BarPicture::new(m, art, test_balls()).expect("the test balls make a kit")
}

/// The page the picture `pic` is fought on with its cover printed on it, as the desk's Page row prints it: where the
/// match's ink stood at the start.
pub(super) fn printed(pic: &BarPicture) -> paper::Paper {
    let m = pic.record();
    paper::Paper::new(m.seed, &m.cover)
}

/// The picture of the sample's `k`th match at 30 fps.
fn picture(k: usize) -> BarPicture {
    picture_of(Arc::new(MATCHES[k].clone()), art(30))
}

/// Every kit has a match of its own in the sample: one of the first [`PAIRED`] by the rule, a later one in [`EXTRA`].
#[test]
fn every_kit_is_in_the_sample() {
    for k in KITS.iter() {
        let its_own = MATCHES.iter().any(|m| m.names[0] == k.fighter);
        assert!(its_own, "{}: give it a match in EXTRA", k.fighter);
    }
}

/// The last frame meets the first: over the video's last bar the room is drawn as it is before the video starts, on a
/// clean page with nobody on it, and by its last frame the next fight's bill has filled up into frame 0 but for its
/// title, which falls to hit on frame 0.
#[test]
fn the_last_frame_meets_the_first() {
    for k in [0, 2, 3, 13] {
        let pic = picture(k);
        let m = pic.record();
        let last = f64::from(m.clock.bars - 1) * m.clock.bar;
        let times = &pic.screen.times;
        assert_eq!((times.room(last - 0.01), times.room(last)), (last - 0.01, last - crate::config::DUR));
        let (first, end) = (pic.frame(0), pic.frame(pic.nf() - 1));
        let under_the_title = 200 * 3 * W..;
        let off = (first.data[under_the_title.clone()].iter().zip(&end.data[under_the_title]))
            .map(|(&a, &b)| f64::from(a.abs_diff(b)))
            .sum::<f64>();
        let mean = off / (3 * W * (H - 200)) as f64;
        assert!(mean < 3.0, "{}: the last frame is {mean:.2} off the first", name(m));
    }
}

#[test]
fn hit_stop_is_a_sixteenth() {
    let (mut stops, mut misses) = (0, 0);
    for m in MATCHES.iter() {
        let stop = m.clock.bar / 16.0;
        for turn in &m.turns {
            let one = turn.t_one;
            let first_hit = turn.hits.iter().any(|h| h.t == one) || turn.bites.iter().any(|b| b.t == one);
            if first_hit {
                assert!(
                    lands(turn),
                    "{}: turn {} hits on the one but does not stop",
                    name(m),
                    turn.n
                );
            }
            if lands(turn) {
                stops += 1;
                // held on the one from the one for a sixteenth, and only then
                for k in 0..64 {
                    let t = one + stop * f64::from(k) / 64.0;
                    assert_eq!(picture_time(m, t), one, "{}: turn {} at {t}", name(m), turn.n);
                }
                for t in [
                    one - stop / 64.0,
                    one - 1e-9,
                    one + stop,
                    one + stop + 1e-9,
                    one + 2.0 * stop,
                ] {
                    assert_eq!(picture_time(m, t), t, "{}: turn {} at {t}", name(m), turn.n);
                }
            } else {
                misses += 1;
                for t in [one, one + stop / 2.0] {
                    assert_eq!(
                        picture_time(m, t),
                        t,
                        "{}: turn {} lands nothing at {t}",
                        name(m),
                        turn.n
                    );
                }
            }
        }
        // over the whole video the picture is held only in those sixteenths
        for f in 0..NF {
            let t = f as f64 / f64::from(FPS);
            let p = picture_time(m, t);
            if p != t {
                let held = m
                    .turns
                    .iter()
                    .any(|turn| lands(turn) && p == turn.t_one && t - p < stop);
                assert!(held, "{}: the picture is at {p} at {t} s", name(m));
            }
        }
    }
    assert!(
        stops > 0 && misses > 0,
        "the sample has {stops} stops and {misses} turns that land nothing"
    );
}

#[test]
fn landing_is_where_the_shot_lands() {
    for m in MATCHES.iter() {
        for turn in &m.turns {
            assert_eq!(lands(turn), landing(m, turn).is_some(), "{}: turn {}", name(m), turn.n);
        }
    }
}

#[test]
fn shot_head_meets_its_contacts() {
    let (mut met, mut shared) = (0, 0);
    for m in MATCHES.iter() {
        let (bar, eighth) = (m.clock.bar, m.clock.bar / 8.0);
        for turn in &m.turns {
            let one = turn.t_one;
            for trace in &turn.traces {
                let pts = &trace.path.pts;
                if pts.is_empty() {
                    assert_eq!(shot_pos(trace, one, bar, one), None);
                    continue;
                }
                let along = lengths(pts);
                let total = along[along.len() - 1];
                let s_at = |t: f64| flown(trace, &along, one, bar, t);
                let due = |slot: u8| one + f64::from(slot) * eighth;
                let first_t = trace.contacts.first().map_or(one, |&(_, slot)| due(slot));
                let launch = first_t - flight::beats(trace.flight) * bar / 4.0;
                // not before it leaves; then from the way's first point
                assert_eq!(shot_pos(trace, one, bar, launch - 1e-6), None, "{}", name(m));
                assert_eq!(shot_pos(trace, one, bar, launch), Some(pts[0]), "{}", name(m));
                // at one speed to its first contact
                let first = trace.contacts.first().map_or(total, |&(share, _)| share * total);
                let half = s_at((launch + first_t) / 2.0).expect("flying");
                assert!(
                    (half - first / 2.0).abs() < 1e-6,
                    "{}: {half} halfway to {first}",
                    name(m)
                );
                // each contact on its own eighth, on its point of the way; one that shares its eighth with the one
                // before, on its way there after it
                for (k, &(share, slot)) in trace.contacts.iter().enumerate() {
                    let s = s_at(due(slot)).expect("flying");
                    if k > 0 && slot <= trace.contacts[k - 1].1 {
                        shared += 1;
                        assert!(
                            s <= share * total + 1e-6,
                            "{}: past a contact before its eighth",
                            name(m)
                        );
                        continue;
                    }
                    met += 1;
                    assert!(
                        (s - share * total).abs() < 1e-6,
                        "{}: {s} along, not {}",
                        name(m),
                        share * total
                    );
                    let p = shot_pos(trace, one, bar, due(slot)).expect("flying");
                    assert!(pts.contains(&p), "{}: {p:?} is not a point of the way", name(m));
                }
                // on along the way, never back and never at a jump
                let (from, to) = (launch, one + 2.0 * bar);
                let mut before = 0.0;
                for i in 0..=960 {
                    let s = s_at(from + (to - from) * f64::from(i) / 960.0).expect("flying");
                    assert!(s >= before - 1e-9, "{}: the head goes back", name(m));
                    before = s;
                }
                for &(_, slot) in &trace.contacts {
                    let (a, b) = (
                        s_at(due(slot) - 1e-7).unwrap_or(0.0),
                        s_at(due(slot) + 1e-7).expect("flying"),
                    );
                    assert!(b - a < 1e-2, "{}: the head jumps {} on eighth {slot}", name(m), b - a);
                }
                // and to the way's end, where it stays
                assert_eq!(
                    shot_pos(trace, one, bar, one + 4.0 * bar),
                    Some(pts[pts.len() - 1]),
                    "{}",
                    name(m)
                );
            }
        }
    }
    assert!(
        met > 0 && shared > 0,
        "contacts met on their eighths: {met}, sharing an eighth: {shared}"
    );
}

/// The video opens, and its cover is, on the line-up card; under it the camera has every ball in the part of the screen
/// that is free for the fight.
#[test]
fn first_frame_has_everybody() {
    let pic = picture(2);
    let cover = pic.cover_frame();
    assert_eq!((cover.w, cover.h, cover.c), (W, H, 3));
    assert!(cover == pic.frame(0));
    let view = pic.camera(0.0);
    for b in &pic.record().balls {
        let (x, y) = to_screen(view, b.x, b.y);
        assert!(camera::clear(x, y, BALL_R * view.2), "{b:?} at ({x:.0}, {y:.0})");
    }
}

#[test]
fn frames_are_pure() {
    let pic = picture(3);
    let picks = [900, 0, 1500, 37, 900, pic.nf() - 1, 37];
    let first: Vec<Rgb8> = picks.iter().map(|&f| pic.frame(f)).collect();
    // in any order, again, and from a second picture of the same match
    let again = picture_of(Arc::new(MATCHES[3].clone()), art(30));
    for (&f, frame) in picks.iter().zip(&first).rev() {
        assert!(pic.frame(f) == *frame && again.frame(f) == *frame, "frame {f}");
        let (logged, log) = pic.frame_logged(f);
        assert!(logged == *frame && log == again.frame_logged(f).1, "frame {f}");
    }
    // past the end, the last frame
    assert!(pic.frame(pic.nf() + 10) == pic.frame(pic.nf() - 1));
    fn shareable<T: Send + Sync>() {}
    shareable::<BarPicture>();
}

#[test]
fn frame_count_follows_fps() {
    let m = Arc::new(MATCHES[4].clone());
    assert_eq!(picture_of(m.clone(), art(30)).nf(), 1830);
    assert_eq!(picture_of(m, art(60)).nf(), 3660);
}

#[test]
fn page_prints_from_its_seed() {
    let m = &MATCHES[5];
    let a = paper::Paper::new(m.seed, &m.cover);
    let b = paper::Paper::new(m.seed, &m.cover);
    let other = paper::Paper::new(m.seed + 1, &m.cover);
    let whole = WHOLE;
    assert!(a.view(whole) == b.view(whole));
    assert!(a.view(whole) != other.view(whole), "the fibre does not follow the seed");
    // each piece of cover in ink: a note head's middle, close up
    let head = (m.cover.iter())
        .find(|p| p.kind == PieceKind::NoteHead)
        .or_else(|| m.cover.first())
        .expect("cover");
    let (x, y) = match head.kind {
        PieceKind::NoteHead => (head.x, head.y),
        // a big note's head hangs 34 its size below its anchor
        PieceKind::BigNote => (head.x, head.y + 34.0 * head.s),
    };
    assert!(head.contains(x, y));
    let close = a.view((x, y, 2.0));
    assert_eq!(close.px(W / 2, H / 2), &INK);
}

#[test]
fn the_lit_page_is_printed_bare() {
    // the lit page's paper is the page printed with no cover (the cover stands in relief on it), through any camera
    let pic = picture(5);
    let (with_cover, bare) = (printed(&pic), paper::Paper::new(pic.record().seed, &[]));
    for view in [WHOLE, (200.0, 150.0, 1.0), (500.0, 400.0, 1.8), (30.0, 600.0, 0.7)] {
        assert!(pic.paper.view(view) == bare.view(view), "{view:?}");
        assert!(
            pic.paper.view(view) != with_cover.view(view),
            "{view:?}: no cover in it"
        );
    }
}

#[test]
fn plain_sprites_are_discs() {
    let sprites = BallSprites::plain([200, 40, 40]);
    for r in BallSprites::MIN_R..=BallSprites::MAX_R {
        let s = sprites.at(r);
        let side = 2 * r as usize + 7;
        assert_eq!((s.w, s.h, s.c), (side, side, 4));
        assert_eq!(s.px(side / 2, side / 2), &[200, 40, 40, 255]);
        assert_eq!(s.px(0, 0), &[0, 0, 0, 0]);
        let solid = s.data.as_chunks::<4>().0.iter().filter(|p| p[3] == 255).count() as f64;
        let disc = bf_core::dmath::PI * f64::from(r * r);
        assert!((solid / disc - 1.0).abs() < 0.08, "radius {r}: {solid} pixels");
        assert!(s.data.as_chunks::<4>().0.iter().all(|p| p[3] == 0 || p[3] == 255));
    }
    assert!(sprites.at(3) == sprites.at(BallSprites::MIN_R));
    assert!(sprites.at(90) == sprites.at(BallSprites::MAX_R));
}

/// A box of the page before light is the whole view's there ([`lit::albedo_in`], [`lit::albedo_view`]), with the
/// specials' marks and without, so the tests that look at a few pixels of many frames see what the page holds: at the
/// ends of three matches with marks on the page, boxes round its middle and at its corners, and a single pixel.
#[test]
fn a_box_of_the_page_is_the_whole_views() {
    for k in [0, 47, 57] {
        let pic = picture(k);
        let m = pic.record();
        let end = picture_time(m, (pic.nf() - 1) as f64 / f64::from(FPS));
        let mk = (m.turns.iter().flat_map(|turn| &turn.marks).next()).expect("a mark on the page");
        for view in [WHOLE, (mk.x, mk.y, 1.0), (30.0, 610.0, 0.8)] {
            let d = Draw {
                pic: &pic,
                p: end,
                view,
            };
            for marks in [false, true] {
                let whole = lit::albedo_view(&lit::World::new(&d, None), marks);
                for b in [
                    [130, 250, 240, 390],
                    [0, 0, 60, 40],
                    [300, 560, W, H],
                    [181, 322, 182, 323],
                ] {
                    let part = lit::albedo_in(&d, marks, b);
                    let [x0, y0, x1, y1] = b;
                    let same = (y0..y1).all(|y| (x0..x1).all(|x| part.px(x, y) == whole.px(x, y)));
                    assert!(same, "{}: the box {b:?} through {view:?}, marks {marks}", name(m));
                }
            }
        }
    }
}

/// A colour's lightness, its luma (Rec. 601): 0 to 255, the ink 28.6 and the paper 236.3.
pub(super) fn luma(c: &[u8]) -> f64 {
    0.299 * f64::from(c[0]) + 0.587 * f64::from(c[1]) + 0.114 * f64::from(c[2])
}

/// Runs `check` on each of `0..n`, shared out over the machine's cores, for a test of so many frames that it would run
/// on alone long after the others.
pub(super) fn on_every_core(n: usize, check: impl Fn(usize) + Sync) {
    let next = AtomicUsize::new(0);
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    std::thread::scope(|s| {
        for _ in 0..cores.min(n) {
            s.spawn(|| {
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    if k >= n {
                        break;
                    }
                    check(k);
                }
            });
        }
    });
}

/// The lit frame's ink is dark: at most this luma where the page's colour before light is the ink.
const LIT_INK: f64 = 60.0;

/// A pop leaves a rest: before the hit that popped it the ball stands on its spot (among the balls the kit draws,
/// [`Lit::balls`], its middle on the spot); once its ring has shattered (half a beat after the hit) the ball is gone
/// from the frame's balls and a quarter rest stands there, raised in ink in the cover's relief: down the spot's middle,
/// nearly every row holds the relief's ink. So it is from then on, and at the video's end the lit frame shows it dark
/// down the spot's middle (at most [`LIT_INK`] on nearly every row).
#[test]
fn pop_leaves_a_rest() {
    let mut pops = 0;
    for (k, m) in MATCHES.iter().enumerate() {
        let pic = picture(k);
        let end = picture_time(m, (pic.nf() - 1) as f64 / f64::from(FPS));
        for h in m.turns.iter().flat_map(|turn| &turn.hits).filter(|h| h.popped) {
            let b = &m.balls[h.ball];
            let view = (b.x, b.y, 1.0);
            // the rows down the spot's middle with ink on them
            let rows =
                |ink: &dyn Fn(usize, usize) -> bool| (305..=335).filter(|&y| (173..=187).any(|x| ink(x, y))).count();
            // the balls the kit draws at a time; before the pop the ball is on its spot, the screen's middle
            let balls = |p: f64| world::shown(&lit::World::new(&Draw { pic: &pic, p, view }, None));
            let before = balls(h.t - 1e-6);
            assert!(
                (before.iter()).any(|s| s.ball == h.ball && bf_core::dmath::hypot(s.s.0 - 180.0, s.s.1 - 320.0) <= 1.5),
                "{}: ball {} before its pop is not on its spot: {before:?}",
                name(m),
                h.ball
            );
            // the video's end, lit
            let last = pic.lit(end, None, view);
            for (p, after) in [h.t + m.clock.bar / 8.0, (h.t + end) / 2.0]
                .map(|p| (p, balls(p)))
                .into_iter()
                .chain([(end, last.balls)])
            {
                let f = pic.scene.relief.at(p, [b.x - 20.0, b.y - 20.0, b.x + 20.0, b.y + 20.0]);
                let raised = rows(&|x, y| {
                    let (px, py) = to_page(view, x as f64 + 0.5, y as f64 + 0.5);
                    f.ink(px, py)
                });
                let gone = after.iter().all(|s| s.ball != h.ball);
                assert!(
                    gone && raised >= 27,
                    "{}: ball {} at {p:.3} after its pop: {} shown, {raised} rows of the rest",
                    name(m),
                    h.ball,
                    if gone { "not" } else { "still" }
                );
            }
            let dark = rows(&|x, y| luma(last.img.px(x, y)) <= LIT_INK);
            assert!(
                dark >= 27,
                "{}: ball {}'s rest lit at the end: {dark} rows dark",
                name(m),
                h.ball
            );
            pops += 1;
        }
    }
    assert!(pops > 40, "{pops} pops");
}

/// Every way a turn's shot flies is on its path: the head meets each contact's point on the contact's own eighth. A way
/// from the shooter leaves its first point its flight's beats before its first contact ([`shot_pos`]); a chain's jump
/// leaves the rim of the ball it jumps from on the eighth that ball was hit, the one before it lands, and a split's
/// piece the point the shot hit on the one ([`leaves`]): nowhere before that, on its first point then.
#[test]
fn shot_on_its_path() {
    let (mut met, mut from_hits) = (0, 0);
    for m in MATCHES.iter() {
        let (bar, eighth) = (m.clock.bar, m.clock.bar / 8.0);
        for turn in &m.turns {
            let one = turn.t_one;
            for (trace, &role) in turn.traces.iter().zip(&leaves(turn)) {
                let pts = &trace.path.pts;
                if pts.is_empty() {
                    continue;
                }
                let along = lengths(pts);
                let total = along[along.len() - 1];
                let close = |a: Option<[f64; 2]>, b: [f64; 2]| {
                    a.is_some_and(|a| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6)
                };
                let leave = match role {
                    Leaves::Shooter => {
                        let first = trace
                            .contacts
                            .first()
                            .map_or(one, |&(_, slot)| one + f64::from(slot) * eighth);
                        first - flight::beats(trace.flight) * bar / 4.0
                    }
                    Leaves::Hit { from, to } => {
                        from_hits += 1;
                        let t0 = one + f64::from(from) * eighth;
                        // a split's piece from the point its shot hit, a chain's jump from the rim of the ball it leaves
                        let left = (turn.hits.iter()).filter(|h| (h.t - t0).abs() < 1e-9).any(|h| {
                            let (dx, dy) = (m.balls[h.ball].x - pts[0][0], m.balls[h.ball].y - pts[0][1]);
                            close(Some([h.x, h.y]), pts[0]) || (dx * dx + dy * dy).sqrt() <= BALL_R + 1e-6
                        });
                        assert!(
                            left,
                            "{}: turn {}: no hit on the eighth {from} where a way leaves",
                            name(m),
                            turn.n
                        );
                        assert!(trace.contacts.iter().all(|&(share, slot)| share == 1.0 && slot == to));
                        assert!(close(
                            way_pos(trace, role, one, bar, one + f64::from(to) * eighth),
                            pts[pts.len() - 1]
                        ));
                        t0
                    }
                };
                assert_eq!(
                    way_pos(trace, role, one, bar, leave - 1e-9),
                    None,
                    "{}: turn {}",
                    name(m),
                    turn.n
                );
                assert!(
                    close(way_pos(trace, role, one, bar, leave), pts[0]),
                    "{}: turn {}",
                    name(m),
                    turn.n
                );
                let mut due_before = f64::NEG_INFINITY;
                for &(share, slot) in &trace.contacts {
                    let due = one + f64::from(slot) * eighth;
                    if due > due_before {
                        let want = point_along(pts, &along, snap(&along, share * total));
                        let at = way_pos(trace, role, one, bar, due);
                        assert!(
                            close(at, want),
                            "{}: turn {}: {at:?} not {want:?} on {slot}",
                            name(m),
                            turn.n
                        );
                        met += 1;
                    }
                    due_before = due_before.max(due);
                }
            }
        }
    }
    assert!(
        met > 1000 && from_hits > 30,
        "{met} contacts met, {from_hits} ways from hits"
    );
}

// The screen over the page (design 6.2).

/// The art with a request: the requester's comment pinned on the line-up card, side A's name their pick, and the end
/// ask on the winner card.
pub(super) fn request_art(fps: u32) -> BarArt {
    let mut a = art(fps);
    let opening = bf_core::fightfile::Opening {
        together: true,
        question: true,
        requested_by: vec!["@bandkid_22".to_string()],
        comment: "flute vs clarinet, who wins this one??".to_string(),
        pick: Some("FLUTE".to_string()),
        count: 7,
        teams: None,
        records: None,
    };
    a.request = Some(RequestArt::new(&opening, &a.names, a.colors.map(|c| c.map(f64::from))));
    a
}

/// The sample's `k`th match drawn with `art`.
fn picture_with(k: usize, art: BarArt) -> BarPicture {
    picture_of(Arc::new(MATCHES[k].clone()), art)
}

/// The balls the frame at the video's time `t` shows ([`world::shown`]): the lit page's at the picture's time with the
/// cards' at `t`, through the camera at `t`.
fn shown(pic: &BarPicture, t: f64) -> Vec<ShownBall> {
    let (p, view) = (picture_time(pic.record(), t), pic.camera(t));
    world::shown(&lit::World::new(&Draw { pic, p, view }, Some(t)))
}

/// The label `info` in the log, if there is one.
fn labelled<'l>(log: &'l DrawLog, info: &str) -> Option<&'l Noted> {
    log.boxes.iter().find(|b| b.kind == Kind::Label && b.info == info)
}

/// Whether the logged box is inside the safe zone (and clear of the apps' buttons).
fn inside(b: &Noted) -> bool {
    crate::config::safe_overshoot(b.x0, b.y0, b.x1, b.y1) == 0
}

/// The pixels of `img` in the box `b` that are `col`.
fn count(img: &Rgb8, [x0, y0, x1, y1]: [i32; 4], col: [u8; 3]) -> usize {
    (y0.max(0)..y1.min(H as i32))
        .flat_map(|y| (x0.max(0)..x1.min(W as i32)).map(move |x| (x, y)))
        .filter(|&(x, y)| img.px(x as usize, y as usize) == col)
        .count()
}

/// The box `b` as the log would hold it, for [`reds`].
fn boxed([x0, y0, x1, y1]: [i32; 4]) -> Noted {
    Noted {
        x0,
        y0,
        x1,
        y1,
        kind: Kind::Panel,
        info: String::new(),
    }
}

/// The pixels of `img` in the box `b` that are the screen's red, or near it.
fn reds(img: &Rgb8, b: &Noted) -> usize {
    (b.y0..b.y1)
        .flat_map(|y| (b.x0..b.x1).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let p = img.px(x as usize, y as usize);
            p[0] > 150 && p[1] < 120 && p[2] < 120
        })
        .count()
}

/// The pixels of `img` in the box `b` that are the screen's gold ([`skin::GOLD`]), or near it.
pub(super) fn golds(img: &Rgb8, b: &Noted) -> usize {
    (b.y0..b.y1)
        .flat_map(|y| (b.x0..b.x1).map(move |x| (x, y)))
        .map(|(x, y)| img.px(x as usize, y as usize))
        .filter(|p| p.iter().zip(skin::GOLD).all(|(&v, g)| v.abs_diff(g) <= 30))
        .count()
}

/// Every word and plate the screen draws stays inside the phone's safe area (design 6.2): the boxes logged every 0.25 s
/// of real matches (1 to 4 a side, K.O.s early and late, matches without one), with and without a request, at 30 and
/// 60 fps. Nothing is filed as a caption, which the safe-zone check reports where it overlaps a panel. The boxes are read
/// off the screen drawn over blank paper ([`BarPicture::log_at`]); wherever a word or a plate of a new kind first shows
/// (a number's digits aside), the finished frame logs the same.
#[test]
fn words_inside_safe_area() {
    let cases = [
        (0, false, 30),
        (2, true, 30),
        (3, true, 60),
        (4, false, 30),
        (13, true, 30),
        (1, false, 30),
        (47, true, 30),
    ];
    let (mut seen, mut kinds) = (BTreeSet::new(), BTreeSet::new());
    for (k, request, fps) in cases {
        let pic = picture_with(k, if request { request_art(fps) } else { art(fps) });
        for q in 0..=244 {
            let t = f64::from(q) * 0.25;
            let f = bf_core::py::round_half_even(t * f64::from(fps)) as usize;
            let log = pic.log_at(f as f64 / f64::from(fps));
            let before = kinds.len();
            kinds.extend((log.boxes.iter()).map(|b| b.info.replace(|c: char| c.is_ascii_digit(), "")));
            if kinds.len() > before {
                assert!(
                    pic.frame_logged(f).1 == log,
                    "{} at {t}: {:?}",
                    name(&MATCHES[k]),
                    log.boxes
                );
            }
            for b in &log.boxes {
                assert!(
                    inside(b),
                    "{} at {t}: {b:?} is outside the safe zone",
                    name(&MATCHES[k])
                );
                assert_ne!(b.kind, Kind::Caption, "{} at {t}: {b:?}", name(&MATCHES[k]));
                seen.insert(b.info.clone());
            }
        }
    }
    let words = [
        "FLUTE",
        "CLARINET",
        "VS",
        "BAR FIGHT",
        "top bar FLUTE",
        "top bar CLARINET",
        "LV2",
        "beat dots",
        "WINS!",
        "winner card",
        "WANT A FIGHT?",
    ];
    for word in words {
        assert!(seen.contains(word), "no {word} logged");
    }
    assert!(seen.iter().any(|w| w.starts_with("K.O. -")), "no K.O. logged");
    assert!(seen.iter().any(|w| w.starts_with('-')), "no damage number logged");
}
