//! The page's tests: the follow cam's rules and the hit stop on real matches (every kit, 1 to 4 a side, 24 to 44 bars,
//! played with their traces), the shot's head, and the picture's frames.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};

use bf_barfight::kit::{KITS, Kit, kit};
use bf_barfight::page::{BALL_R, PieceKind};
use bf_barfight::time::clock_at;
use bf_barfight::world::{StatusKind, shells};
use bf_barfight::{Match, Play, Setup, run};
use bf_core::fightfile::BarSettings;

use super::camera::{WHOLE, landing, lands, to_screen};
use super::*;
use crate::boxlook::BallArt;
use crate::config::{FPS, H, NF, W};
use crate::look::DefaultLook;
use crate::sprite::{Face, Mesh};

/// The tempos the sample is played at, on the clock the videos have: 24, 26, 31 (twice), 36, 40 and 44 bars.
pub(super) const TEMPOS: [f64; 7] = [96.0, 104.0, 118.0, 126.0, 140.0, 156.0, 172.0];

/// Matches the sample adds by hand (side A, side B, balls a side, tempo, seed), for what the rest may miss.
const EXTRA: [(&str, &str, u8, f64, u64); 20] = [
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
    // the ten of December 2026, kits 51 to 60, each against the next: all three of its specials, and a K.O.
    ("BASS RECORDER", "CONTRA-ALTO CLARINET", 3, 118.0, 1006),
    ("CONTRA-ALTO CLARINET", "CIMBASSO", 2, 156.0, 1000),
    ("CIMBASSO", "BASS FLUTE", 4, 104.0, 1013),
    ("BASS FLUTE", "BASS TROMBONE", 3, 140.0, 1021),
    ("BASS TROMBONE", "ALTO CLARINET", 2, 96.0, 1004),
    ("ALTO CLARINET", "SARRUSOPHONE", 3, 126.0, 1000),
    ("SARRUSOPHONE", "GLOCKENSPIEL", 2, 172.0, 1000),
    ("GLOCKENSPIEL", "BASS OBOE", 4, 118.0, 1004),
    ("BASS OBOE", "VIBRAPHONE", 3, 156.0, 1006),
    ("VIBRAPHONE", "BASS RECORDER", 3, 104.0, 1002),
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
        clock: clock_at(bpm),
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
    page_of(m, m.seed, true, None)
}

/// The page of the match `m` as the seed `seed` prints it, with its cover printed on it or bare, washed in the colours
/// `sides` or not.
fn page_of(m: &Match, seed: u64, printed: bool, sides: Option<[[u8; 3]; 2]>) -> paper::Paper {
    let stand: Vec<(f64, f64)> = m.balls.iter().map(|b| (b.x, b.y)).collect();
    paper::Paper::new(seed, &m.cover, &stand, printed, sides)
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

/// With one and two balls a side every glass that the rules break bursts on that blow, and the ball goes on in its next
/// one: it has that many fewer in hand, the new one holds what the ball has over the spares' share, and only a ball
/// without a spare is ever drunk down to nothing. With more a side no ball has a second glass.
#[test]
fn a_glass_bursts_where_the_rules_break_it() {
    let mut broken = 0;
    for m in MATCHES.iter() {
        let lives = balls::Lives::new(m);
        let all = usize::from(shells((m.balls.len() / 2) as u8));
        let told: Vec<(usize, f64)> = (m.turns.iter().flat_map(|t| &t.status))
            .filter(|st| st.what == StatusKind::Shell)
            .map(|st| (st.ball, st.t))
            .collect();
        for ball in 0..m.balls.len() {
            assert_eq!(lives.spare(ball, 0.0), all, "{}", name(m));
            for b in lives.took(ball) {
                let gone = told.iter().filter(|&&(of, t)| of == ball && t <= b.t).count();
                let free = b.t + b.held;
                assert_eq!(
                    lives.spare(ball, free),
                    all - gone,
                    "{}, ball {ball} at {}",
                    name(m),
                    b.t
                );
                let (drink, _) = lives.drink(ball, free);
                assert!((0.0..=1.0).contains(&drink) && (drink > 0.0 || b.popped), "{}", name(m));
                if b.broke > 0 {
                    // (those still to come are in the list too: a glass shows none before it lands)
                    let new = lives.marks(ball, free).iter().all(|k| k.t > b.t);
                    assert!(new, "{}: cracks in a new glass", name(m));
                    assert!(lives.shed(ball, free + 1e-6).is_some_and(|t| t < 1e-5), "{}", name(m));
                }
            }
        }
        broken += told.len();
    }
    assert!(broken > 20, "only {broken} glasses burst in the sample");
}

/// A ball that a blow knocks to another place slides there: it is where the blow found it until that lets it go, and a beat
/// after the blow it rests where the record has it, without a leap on the way.
#[test]
fn a_knocked_ball_slides_to_its_new_place() {
    let mut knocked = 0;
    for m in MATCHES.iter() {
        let (lives, beat) = (balls::Lives::new(m), m.clock.bar / 4.0);
        for turn in &m.turns {
            for k in &turn.knocks {
                let [x, y] = m.place(k.ball, k.t);
                let here = lives.place(k.ball, k.t);
                let off = bf_core::dmath::hypot(here.0 - x, here.1 - y);
                assert!(off < 1e-9, "{}, turn {}: {off} from where it was hit", name(m), turn.n);
                let there = lives.place(k.ball, k.t + beat);
                let off = bf_core::dmath::hypot(there.0 - k.x, there.1 - k.y);
                assert!(off < 1e-9, "{}, turn {}: {off} from {k:?}", name(m), turn.n);
                let far = bf_core::dmath::hypot(k.x - x, k.y - y);
                let frame = |i: u32| lives.place(k.ball, k.t + f64::from(i) / f64::from(FPS));
                let leaps = (0..60).map(|i| (frame(i), frame(i + 1)));
                let leap = leaps
                    .map(|(a, b)| bf_core::dmath::hypot(b.0 - a.0, b.1 - a.1))
                    .fold(0.0, f64::max);
                assert!(
                    leap < 0.3 * far,
                    "{}, turn {}: {leap} of {far} in a frame",
                    name(m),
                    turn.n
                );
                knocked += 1;
            }
        }
    }
    assert!(knocked > 20, "only {knocked} balls are knocked away in the sample");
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
    let mut met = 0;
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
                    // (a beam touches a ball's rim between two points of its way)
                    let there = |q: &[f64; 2]| bf_core::dmath::hypot(p[0] - q[0], p[1] - q[1]) < 1e-6;
                    let on = !matches!(turn.play, Play::Shot) || pts.iter().any(there);
                    assert!(on, "{}: {p:?} is not a point of the way", name(m));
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
    assert!(met > 0, "no contact met on its eighth");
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
    let a = page_of(m, m.seed, true, None);
    let b = page_of(m, m.seed, true, None);
    let other = page_of(m, m.seed + 1, true, None);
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
    // the lit page's paper is the page printed with no cover (the cover stands in relief on it) and washed in its sides'
    // colours, through any camera
    let pic = picture(5);
    let m = pic.record();
    let [with_cover, bare] = [true, false].map(|cover| page_of(m, m.seed, cover, Some(pic.art.colors)));
    for view in [WHOLE, (200.0, 150.0, 1.0), (500.0, 300.0, 1.8), (100.0, 380.0, 0.7)] {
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
/// How long after its pop a ball's instrument, thrown up at the lens, is out of the picture again, seconds, however
/// fast the song is.
const DOWN_S: f64 = 1.2;

/// A pop leaves a rest: before the hit that popped it the ball stands on its spot (among the balls the kit draws,
/// [`Lit::balls`], its middle less than a ball away from it: an earlier blow of the turn may have driven it); half a
/// beat after the hit the ball is gone from the frame's balls for good. Two beats after the hit, once what the pop threw
/// up is down again ([`DOWN_S`]), the lit frame shows the rest sign on its mat dark down the spot's middle (at most
/// [`LIT_INK`] on nearly every row): but for the last turn's pops, over which the guests reach to cheer, and in a song so
/// fast that its mat sinks into the dark by then ([`balls::DARKENS`]).
#[test]
fn pop_leaves_a_rest() {
    let mut pops = 0;
    // (in a few matches: each takes a picture of its own)
    for (k, m) in MATCHES.iter().enumerate().step_by(12) {
        let pic = picture(k);
        let end = picture_time(m, (pic.nf() - 1) as f64 / f64::from(FPS));
        let hits = (m.turns.iter()).flat_map(|turn| turn.hits.iter().map(move |h| (turn.n, h)));
        for (n, h) in hits.filter(|(_, h)| h.popped) {
            let [x, y] = m.place(h.ball, h.t);
            let view = (x, y, 1.0);
            // the rows down the spot's middle with ink on them
            let rows =
                |ink: &dyn Fn(usize, usize) -> bool| (305..=335).filter(|&y| (173..=187).any(|x| ink(x, y))).count();
            // the balls the kit draws at a time; before the pop the ball is on its spot, the screen's middle
            let balls = |p: f64| world::shown(&lit::World::new(&Draw { pic: &pic, p, view }, None));
            let before = balls(h.t - 1e-6);
            assert!(
                (before.iter())
                    .any(|s| s.ball == h.ball && bf_core::dmath::hypot(s.s.0 - 180.0, s.s.1 - 320.0) <= BALL_R),
                "{}: ball {} before its pop is not on its spot: {before:?}",
                name(m),
                h.ball
            );
            for (p, after) in [h.t + m.clock.bar / 8.0, (h.t + end) / 2.0, end].map(|p| (p, balls(p))) {
                let gone = after.iter().all(|s| s.ball != h.ball);
                assert!(
                    gone,
                    "{}: ball {} still stands at {p:.3}, after its pop",
                    name(m),
                    h.ball
                );
            }
            pops += 1;
            if n as usize == m.turns.len() {
                continue;
            }
            let down = (m.clock.bar / 2.0).max(DOWN_S);
            if down / (m.clock.bar / 4.0) > (balls::DARKENS.0 + balls::DARKENS.1) / 2.0 {
                continue;
            }
            let lit = pic.lit(h.t + down, None, view);
            let dark = rows(&|x, y| luma(lit.img.px(x, y)) <= LIT_INK);
            let gone = lit.balls.iter().all(|s| s.ball != h.ball);
            assert!(
                gone && dark >= 27,
                "{}: ball {}'s rest {down:.2} s after its pop: {dark} rows dark",
                name(m),
                h.ball
            );
        }
    }
    assert!(pops > 2, "{pops} pops");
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
        let h_eighths = |t: f64| (t / eighth * 1e6).round() / 1e6;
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
                        // (one that jumps on from a hit on the bar's last eighth lands on that too, and flies over the
                        // eighth before it)
                        let same = |t: f64| (h_eighths(t - t0)).abs() < 1e-6 || (to == 7 && h_eighths(t - t0) == 1.0);
                        let left = (turn.hits.iter()).filter(|h| same(h.t)).any(|h| {
                            let [x, y] = m.place(h.ball, h.t);
                            let (dx, dy) = (x - pts[0][0], y - pts[0][1]);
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
