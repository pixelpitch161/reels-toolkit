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

use super::camera::{WHOLE, Z_KO, Z_MAX, Z_MIN, landing, lands, to_page, to_screen};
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

/// Each frame of the video at 30 fps: its time, its picture time and the camera then, as the picture has it (the
/// camera on the video's time).
fn frames(m: &Match, keys: &[CamKey]) -> Vec<(f64, f64, (f64, f64, f64))> {
    (0..NF)
        .map(|f| {
            let t = f as f64 / f64::from(FPS);
            (t, picture_time(m, t), cam_at(keys, t))
        })
        .collect()
}

/// Whether `t` is on the beat grid (beats `beat` long, from 0).
fn on_beat(t: f64, beat: f64) -> bool {
    let u = t / beat;
    (u - u.round()).abs() < 1e-6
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

/// Whether the turn fired a wide special, which the camera pulls back for: a beam, a wave, a big ring, a fan or every
/// ball.
fn wide(turn: &Turn) -> bool {
    matches!(
        turn.play,
        Play::Special {
            form: Form::Beam | Form::Wave | Form::BigRing | Form::Fan | Form::EveryBall,
            ..
        }
    )
}

/// The part of the screen the camera frames what it shows into (R35, R41): the safe zone from the row under the top
/// bar and the beat dots down.
const FRAMED: (i32, i32, i32, i32) = (SAFE.0, hud::UNDER_DOTS, SAFE.2, SAFE.3);

/// Whether the screen box (`x0`, `y0`, `x1`, `y1`) is inside `zone`.
fn within([x0, y0, x1, y1]: [f64; 4], zone: (i32, i32, i32, i32)) -> bool {
    let (sx0, sy0, sx1, sy1) = zone;
    let e = 1e-6;
    x0 >= f64::from(sx0) - e && y0 >= f64::from(sy0) - e && x1 <= f64::from(sx1) + e && y1 <= f64::from(sy1) + e
}

/// Whether the screen box (`x0`, `y0`, `x1`, `y1`) is inside the safe zone.
fn in_safe(b: [f64; 4]) -> bool {
    within(b, SAFE)
}

/// Whether the screen box (`x0`, `y0`, `x1`, `y1`) is inside the camera's frame ([`FRAMED`]).
fn in_frame(b: [f64; 4]) -> bool {
    within(b, FRAMED)
}

/// The middle of the camera's frame ([`FRAMED`]), on the screen.
fn frame_middle() -> (f64, f64) {
    let (x0, y0, x1, y1) = FRAMED;
    (f64::from(x0 + x1) / 2.0, f64::from(y0 + y1) / 2.0)
}

/// The screen box round the page circles `on` (`x`, `y`, `r`) through the camera `view`.
fn screen_box(view: (f64, f64, f64), on: &[[f64; 3]]) -> [f64; 4] {
    let mut b = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for &[x, y, r] in on {
        let (sx, sy) = to_screen(view, x, y);
        let r = r * view.2;
        b = [b[0].min(sx - r), b[1].min(sy - r), b[2].max(sx + r), b[3].max(sy + r)];
    }
    b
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
    page_of(m, m.seed, true)
}

/// The page of the match `m` as the seed `seed` prints it, with its cover printed on it or bare.
fn page_of(m: &Match, seed: u64, printed: bool) -> paper::Paper {
    let stand: Vec<(f64, f64)> = m.balls.iter().map(|b| (b.x, b.y)).collect();
    paper::Paper::new(seed, &m.cover, &stand, printed)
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

#[test]
fn zoom_in_range() {
    let mut close_ups = 0;
    for m in MATCHES.iter() {
        let keys = cam_plan(m);
        let ko = m.t_ko.unwrap_or(f64::INFINITY);
        let most = |t: f64| if t >= ko { Z_KO } else { Z_MAX };
        for k in &keys {
            assert!(
                k.z >= Z_MIN - 1e-12 && k.z <= most(k.t) + 1e-12,
                "{}: the key {k:?} is out of range (K.O. at {ko})",
                name(m)
            );
        }
        for (t, _, (_, _, z)) in frames(m, &keys) {
            assert!(
                z >= Z_MIN - 1e-12 && z <= most(t) + 1e-12,
                "{}: zoom {z} at {t} s (K.O. at {ko})",
                name(m)
            );
            if z > Z_MAX + 1e-9 {
                close_ups += 1;
            }
        }
    }
    assert!(close_ups > 0, "no K.O. close-up in the sample");
}

#[test]
fn moves_start_on_beats() {
    for m in MATCHES.iter() {
        let keys = cam_plan(m);
        let beat = m.clock.bar / 4.0;
        // the keys: in time order, and every glide (two keys of different views) starts on a beat and takes time
        for w in keys.windows(2) {
            let (a, b) = (w[0], w[1]);
            assert!(a.t <= b.t, "{}: keys out of order: {a:?}, {b:?}", name(m));
            if a.view() != b.view() {
                assert!(
                    on_beat(a.t, beat),
                    "{}: a glide starts off the beat: {a:?} to {b:?}",
                    name(m)
                );
                assert!(b.t > a.t, "{}: a cut at {}: {a:?} to {b:?}", name(m), a.t);
            }
        }
        // the frames: a still camera starts to move only on a beat (the camera runs on the video's time)
        let cams = frames(m, &keys);
        for f in 1..cams.len() {
            let (t0, _, before) = cams[f - 1];
            let (t1, _, now) = cams[f];
            let still = f < 2 || cams[f - 2].2 == before;
            if now != before && still {
                let next_beat = (t0 / beat - 1e-9).ceil() * beat;
                assert!(
                    next_beat < t1,
                    "{}: the camera starts to move between {t0} and {t1} s, with no beat between",
                    name(m)
                );
            }
        }
    }
}

/// The camera shows the whole page at both ends of the video, at 30 and 60 fps, and holds it there: through bar 1,
/// while the balls fly from the line-up card to their spots on the page as it shows them, and from the end of the last
/// bar's glide back, where they fly back. The page the match leaves is not the page it started on (its holes, rests
/// and marks stay to the end): every row where they differ is under the line-up card, which comes back to hide them.
#[test]
fn loop_view_matches() {
    for m in MATCHES.iter() {
        let keys = cam_plan(m);
        let (bar, last) = (m.clock.bar, f64::from(m.clock.bars - 1) * m.clock.bar);
        for fps in [30u32, 60] {
            let nf = (f64::from(fps) * crate::config::DUR) as usize;
            for f in 0..nf {
                let t = f as f64 / f64::from(fps);
                if t < bar || t >= last + 0.75 * bar {
                    assert_eq!(cam_at(&keys, t), WHOLE, "{} at {t} ({fps} fps)", name(m));
                }
            }
        }
    }
    let mut changed = 0;
    for k in [0, 2, 3, 13] {
        let pic = picture(k);
        let m = pic.record();
        let end = (pic.nf() - 1) as f64 / f64::from(pic.fps());
        // the page under the card, in the light of the bill
        let page = |t: f64| pic.look_at(t, pic.camera(t));
        let (first, left) = (page(0.0), page(end));
        let mut rows = 0;
        for y in 0..H {
            let differ = (0..W).filter(|&x| first.px(x, y) != left.px(x, y)).count();
            if differ > 0 {
                assert!(
                    (cards::CARD_Y.0..cards::CARD_Y.1).contains(&(y as i32)),
                    "{}: the page differs at the ends on row {y}, outside the card",
                    name(m)
                );
                rows += 1;
            }
            changed += differ;
        }
        assert!(rows > 0, "{}: the match left nothing on the page", name(m));
    }
    assert!(changed > 1000);
}

#[test]
fn no_bounce_between_moves() {
    for m in MATCHES.iter() {
        let keys = cam_plan(m);
        for w in keys.windows(2) {
            let (a, b) = (w[0], w[1]);
            if b.t <= a.t {
                continue;
            }
            // the zoom goes one way all through the glide, and so do the centre's two coordinates
            let at = |u: f64| cam_at(&keys, if u < 1.0 { a.t + (b.t - a.t) * u } else { b.t });
            let steps: Vec<(f64, f64, f64)> = (0..=200).map(|k| at(f64::from(k) / 200.0)).collect();
            for s in steps.windows(2) {
                let ((x0, y0, z0), (x1, y1, z1)) = (s[0], s[1]);
                for (v0, v1, from, to, what) in [
                    (z0, z1, a.z, b.z, "zoom"),
                    (x0, x1, a.cx, b.cx, "across"),
                    (y0, y1, a.cy, b.cy, "down"),
                ] {
                    let ok = if to >= from { v1 >= v0 } else { v1 <= v0 };
                    assert!(ok, "{}: the {what} bounces in the glide {a:?} to {b:?}", name(m));
                }
            }
            assert_eq!(steps[0], a.view(), "{}", name(m));
            assert_eq!(steps[200], b.view(), "{}", name(m));
            // eased in and out: still at both ends
            let (x0, y0, z0) = at(1e-3);
            let (x1, y1, z1) = at(1.0 - 1e-3);
            let tiny = 1e-7 * (1.0 + (b.cx - a.cx).abs() + (b.cy - a.cy).abs());
            assert!(
                (x0 - a.cx).abs() + (y0 - a.cy).abs() + (z0 - a.z).abs() < tiny,
                "{}: {a:?} jumps",
                name(m)
            );
            assert!(
                (b.cx - x1).abs() + (b.cy - y1).abs() + (b.z - z1).abs() < tiny,
                "{}: {b:?} jumps",
                name(m)
            );
        }
        // the frames: from one frame to the next the zoom goes the way of the glide they are in, and holds between
        // glides; nothing pulses on the beat (the camera runs on the video's time)
        let cams = frames(m, &keys);
        for w in cams.windows(2) {
            let ((t0, _, (_, _, z0)), (t1, _, (_, _, z1))) = (w[0], w[1]);
            let k = keys.partition_point(|k| k.t <= t0);
            if k == 0 || k == keys.len() || keys.partition_point(|k| k.t <= t1) != k {
                continue;
            }
            let (a, b) = (keys[k - 1], keys[k]);
            let ok = match b.z.total_cmp(&a.z) {
                std::cmp::Ordering::Greater => z1 >= z0,
                std::cmp::Ordering::Less => z1 <= z0,
                std::cmp::Ordering::Equal => z1 == z0,
            };
            assert!(
                ok,
                "{}: the zoom goes from {z0} to {z1} at {t1} s, in {a:?} to {b:?}",
                name(m)
            );
        }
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

/// The hit stop holds the picture on the one while the camera's punch eases in over it on the video's time (R34):
/// each frame in a stop is the page at the one through the camera then, its zoom climbing frame by frame, and the
/// punch is done as the stop ends. Over the sample, each follow ends at its aim's zoom + 0.15 and each punch at its
/// zoom on the one + 0.12, both at most 1.4.
#[test]
fn the_hit_stop_holds_the_frame() {
    let pic = picture(1);
    let m = pic.record();
    let stop = m.clock.bar / 16.0;
    let fps = f64::from(pic.fps());
    let turn = (m.turns.iter())
        .filter(|turn| lands(turn) && pic.camera(turn.t_one).2 < Z_MAX - 0.12)
        .find(|turn| {
            // three frames at least in the stop
            let first = (turn.t_one * fps).ceil();
            (first + 2.0) / fps < turn.t_one + stop
        })
        .expect("a turn whose stop holds three frames, short of the closest zoom");
    let first = (turn.t_one * fps).ceil() as usize;
    let held: Vec<usize> = (first..)
        .take_while(|&f| (f as f64) / fps < turn.t_one + stop)
        .collect();
    let mut zoom = pic.camera(turn.t_one).2;
    for (k, &f) in held.iter().enumerate() {
        let t = f as f64 / fps;
        assert_eq!(picture_time(m, t), turn.t_one, "frame {f}");
        let view = pic.camera(t);
        // the page held at the one, the screen over it on the video's time
        let (mut held_page, mut log) = pic.draw(turn.t_one, view);
        pic.screen(&mut held_page, &mut log, t, view, None);
        assert!(pic.frame(f) == held_page, "frame {f} is not the page at the one");
        assert!(
            view.2 > zoom || (k == 0 && view.2 == zoom),
            "frame {f}: the zoom goes from {zoom} to {} in the stop",
            view.2
        );
        zoom = view.2;
    }
    let (z_one, z_done) = (pic.camera(turn.t_one).2, pic.camera(turn.t_one + stop).2);
    assert!(zoom < z_done, "the punch is done before the stop ends");
    assert_eq!(z_done, (z_one + 0.12).min(Z_MAX), "the punch ends at {z_done}");
    // over the sample
    let (mut follows, mut punches) = (0, 0);
    for m in MATCHES.iter() {
        let keys = cam_plan(m);
        let (beat, stop) = (m.clock.bar / 4.0, m.clock.bar / 16.0);
        let z = |t: f64| cam_at(&keys, t).2;
        for turn in turn_shots(m) {
            let one = turn.t_one;
            if let Some(tr) = turn.traces.first()
                && !wide(turn)
            {
                // the follow, from the beat at or after the shot leaves (a beat after the aim at the soonest)
                let launch = one - flight::beats(tr.flight) * beat;
                let from = ((launch / beat - 1e-6).ceil() * beat).max(turn.t_aim + beat);
                let want = (z(from) + 0.15).min(Z_MAX);
                assert!(
                    (z(one) - want).abs() < 1e-12,
                    "{}: turn {} follows to {}, not {want}",
                    name(m),
                    turn.n,
                    z(one)
                );
                follows += 1;
            }
            if lands(turn) {
                let want = (z(one) + 0.12).min(Z_MAX);
                assert!(
                    (z(one + stop) - want).abs() < 1e-12,
                    "{}: turn {} punches to {}, not {want}",
                    name(m),
                    turn.n,
                    z(one + stop)
                );
                punches += 1;
            }
        }
    }
    assert!(follows > 0 && punches > 0);
}

#[test]
fn ko_closes_up_on_the_shooter() {
    let (mut checked, mut at_aim, mut later) = (0, 0, 0);
    for m in MATCHES.iter() {
        let Some((by, t_ko, turn)) = ko_shooter(m) else {
            continue;
        };
        let keys = cam_plan(m);
        let bar = m.clock.bar;
        let last_bar = f64::from(m.clock.bars - 1) * bar;
        // the camera is past 1.4 only after the K.O. (zoom_in_range), and closes up before the last bar
        let z_at = |t: f64| cam_at(&keys, t).2;
        assert!(z_at(t_ko) <= Z_MAX + 1e-12, "{}", name(m));
        if t_ko + 2.0 * bar > last_bar {
            assert!(z_at(last_bar) > Z_MAX, "{}: no close-up before the last bar", name(m));
            continue;
        }
        checked += 1;
        // the push starts after the K.O. (or on it, where the K.O. lands on a beat: the beat as the beat grid has it
        // may be a rounding before the K.O.'s eighth)
        let close = keys.iter().position(|k| k.z == Z_KO).expect("the close-up's key");
        let start = keys[close - 1].t;
        assert!(
            start >= t_ko - 1e-9,
            "{}: the close-up starts at {start}, before the K.O.",
            name(m)
        );
        if turn.play == Play::Over {
            at_aim += 1;
        } else if t_ko > turn.t_one {
            later += 1;
        }
        // done within the K.O.'s bar and a beat, and held to the last bar
        for t in [t_ko + bar + bar / 4.0, (t_ko + last_bar) / 2.0, last_bar] {
            let view = cam_at(&keys, t);
            assert!((view.2 - Z_KO).abs() < 1e-9, "{}: zoom {} at {t} s", name(m), view.2);
            // on the shooter: whole in the camera's frame, in its middle as near as the page's edge lets it (the
            // page's edge on the screen's edge), or as near as keeps it in the frame (on the frame's edge)
            let ball = &m.balls[by];
            let (sx, sy) = to_screen(view, ball.x, ball.y);
            let r = BALL_R * Z_KO;
            assert!(
                in_frame([sx - r, sy - r, sx + r, sy + r]),
                "{}: ball {by} at ({sx}, {sy}) is not all in the camera's frame",
                name(m)
            );
            let (mx, my) = frame_middle();
            let (half_w, half_h) = (W as f64 / 2.0 / Z_KO, H as f64 / 2.0 / Z_KO);
            let edge_x = (view.0 - half_w).abs() < 1e-9 || (view.0 - (PAGE_W - half_w)).abs() < 1e-9;
            let edge_y = (view.1 - half_h).abs() < 1e-9 || (view.1 - (PAGE_H - half_h)).abs() < 1e-9;
            let (sx0, sy0, sx1, sy1) = FRAMED;
            let rim_x = (sx - r - f64::from(sx0)).abs() < 1e-6 || (sx + r - f64::from(sx1)).abs() < 1e-6;
            let rim_y = (sy - r - f64::from(sy0)).abs() < 1e-6 || (sy + r - f64::from(sy1)).abs() < 1e-6;
            assert!(
                (sx - mx).abs() < 1e-6 || edge_x || rim_x,
                "{}: ball {by} at {sx} across",
                name(m)
            );
            assert!(
                (sy - my).abs() < 1e-6 || edge_y || rim_y,
                "{}: ball {by} at {sy} down",
                name(m)
            );
        }
    }
    assert!(
        checked > 0 && at_aim > 0 && later > 0,
        "K.O.s checked: {checked}, {at_aim} at the aim, {later} later"
    );
}

/// At each aim the camera frames the shooter and its target ring (as big as the shot's reach) into the safe zone under
/// the top bar and the beat dots (R35, R41); only where the two lie too far apart to fit in it even at the whole page's
/// zoom are they on the screen round it, as far as they lie on the page.
#[test]
fn aim_shows_shooter_and_ring() {
    let (mut aims, mut too_wide) = (0, 0);
    for m in MATCHES.iter() {
        let keys = cam_plan(m);
        for turn in turn_shots(m) {
            let (Some(shooter), Some(ring)) = (turn.ball, ring_of(m, turn)) else {
                continue;
            };
            aims += 1;
            let me = &m.balls[shooter];
            let on = [[me.x, me.y, BALL_R], ring];
            // the view the aim's glide ends on, before the shot lands
            let aim = (keys.iter())
                .find(|k| k.t > turn.t_aim && k.t < turn.t_one)
                .expect("the aim's key");
            let b = screen_box(aim.view(), &on);
            let (x0, y0, x1, y1) = FRAMED;
            if b[2] - b[0] <= f64::from(x1 - x0) && b[3] - b[1] <= f64::from(y1 - y0) {
                assert!(
                    in_frame(b),
                    "{}: turn {} frames its shooter and ring at {b:?}",
                    name(m),
                    turn.n
                );
            } else {
                too_wide += 1;
                assert_eq!(aim.z, Z_MIN, "{}: turn {}", name(m), turn.n);
                let (left, top) = to_screen(aim.view(), 0.0, 0.0);
                let (right, bottom) = to_screen(aim.view(), PAGE_W, PAGE_H);
                let on_page = [b[0].max(left), b[1].max(top), b[2].min(right), b[3].min(bottom)];
                assert!(
                    on_page[0] >= 0.0 && on_page[1] >= 0.0 && on_page[2] <= W as f64 && on_page[3] <= H as f64,
                    "{}: turn {} shows its shooter and ring at {b:?}",
                    name(m),
                    turn.n
                );
            }
        }
    }
    assert!(
        aims > 0 && too_wide * 20 < aims,
        "{too_wide} of {aims} aims too wide for the camera's frame"
    );
}

/// On the one the camera's punch lands on the landing, which is in the safe zone under the top bar and the beat dots as
/// the punch starts (for a wide special, framed whole at its aim, where its aim fits in it) and when it is done (R35,
/// R41).
#[test]
fn the_landing_is_in_the_safe_zone() {
    let mut landings = 0;
    for m in MATCHES.iter() {
        let keys = cam_plan(m);
        let stop = m.clock.bar / 16.0;
        for turn in turn_shots(m) {
            let Some([x, y]) = landing(m, turn) else {
                continue;
            };
            landings += 1;
            let at = |t: f64| {
                let (sx, sy) = to_screen(cam_at(&keys, t), x, y);
                in_frame([sx, sy, sx, sy])
            };
            assert!(at(turn.t_one + stop), "{}: turn {} after the punch", name(m), turn.n);
            assert!(
                at(turn.t_one) || (wide(turn) && cam_at(&keys, turn.t_one).2 == Z_MIN),
                "{}: turn {} on the one",
                name(m),
                turn.n
            );
        }
    }
    assert!(landings > 0);
}

/// As the camera follows a shot, the shot's head stays on the screen all the way from the shooter to its landing,
/// and in the safe zone in all but a few follows (R35). The camera frames the shot's way at its aim and its landing at
/// its end, not each moment between: a head flying up ahead of the camera leaves its frame (the safe zone under the top
/// bar and the beat dots, R41) over the top for a moment, under the top bar, in about one follow in ten.
#[test]
fn the_head_stays_on_screen() {
    let (mut follows, mut out_of_safe, mut out_of_frame) = (0, 0, 0);
    for m in MATCHES.iter() {
        let keys = cam_plan(m);
        let beat = m.clock.bar / 4.0;
        for turn in turn_shots(m).filter(|turn| !wide(turn)) {
            let Some(tr) = turn.traces.first().filter(|tr| !tr.path.pts.is_empty()) else {
                continue;
            };
            follows += 1;
            let first = tr.contacts.first().map_or(turn.t_one, |&(_, slot)| {
                turn.t_one + f64::from(slot) * m.clock.bar / 8.0
            });
            let launch = first - flight::beats(tr.flight) * beat;
            let (mut safe, mut framed) = (true, true);
            for k in 0..=96 {
                let t = launch + (turn.t_one - launch) * f64::from(k) / 96.0;
                let [x, y] = shot_pos(tr, turn.t_one, m.clock.bar, t).expect("flying");
                let (sx, sy) = to_screen(cam_at(&keys, t), x, y);
                assert!(
                    (0.0..=W as f64).contains(&sx) && (0.0..=H as f64).contains(&sy),
                    "{}: turn {}'s head at ({sx}, {sy}) at {t} s",
                    name(m),
                    turn.n
                );
                safe &= in_safe([sx, sy, sx, sy]);
                framed &= in_frame([sx, sy, sx, sy]);
            }
            out_of_safe += usize::from(!safe);
            out_of_frame += usize::from(!framed);
        }
    }
    assert!(
        follows > 0 && out_of_safe * 20 <= follows,
        "{out_of_safe} of {follows} follows leave the safe zone"
    );
    assert!(
        out_of_frame * 8 <= follows,
        "{out_of_frame} of {follows} follows leave the camera's frame"
    );
}

/// The camera frames what it shows below the top bar and the beat dots (R41), so no framing it settles on puts a
/// ball's middle under them: wherever a ball stands on the page, the view on it at every zoom (a follow's, a punch's,
/// the K.O.'s close-up) and an aim's view of it, alone or with a ring round another ball, keep its middle below the
/// dots; and on the sample's matches, so does each aim for its shooter and its target, each punch for its landing and
/// the K.O.'s close-up for its shooter.
#[test]
fn framings_clear_the_top_bar() {
    // below the dots' plate, the lowest of the screen's parts up there (the top bar is rows 100 to 145, the dots 149
    // to 164)
    let clear = |view: (f64, f64, f64), [x, y]: [f64; 2]| to_screen(view, x, y).1 >= f64::from(hud::DOTS[3]);
    let zooms = [Z_MIN, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.3, Z_MAX, Z_KO];
    // every spot a ball's middle can stand on, and the rings round a few of them
    let spot = |i: u32, j: u32, n: u32| {
        let u = |k: u32, page: f64| BALL_R + (page - 2.0 * BALL_R) * f64::from(k) / f64::from(n);
        [u(i, PAGE_W), u(j, PAGE_H)]
    };
    let spots: Vec<[f64; 2]> = (0..=24).flat_map(|i| (0..=24).map(move |j| spot(i, j, 24))).collect();
    let rings: Vec<[f64; 3]> = (0..=4)
        .flat_map(|i| (0..=4).map(move |j| spot(i, j, 4)))
        .flat_map(|[x, y]| [[x, y, BALL_R + 8.0], [x, y, 90.0]])
        .collect();
    for &c in &spots {
        for z in zooms {
            let view = camera::view(c, z);
            assert!(clear(view, c), "the view on {c:?} at zoom {z}: {view:?}");
        }
        let alone = camera::fit(&[[c[0], c[1], BALL_R]]);
        assert!(clear(alone, c), "an aim at {c:?}: {alone:?}");
        for &[x, y, r] in &rings {
            let view = camera::fit(&[[c[0], c[1], BALL_R], [x, y, r]]);
            assert!(
                clear(view, c) && clear(view, [x, y]),
                "an aim from {c:?} at the ring {:?}: {view:?}",
                [x, y, r]
            );
        }
    }
    let (mut aims, mut punches, mut kos) = (0, 0, 0);
    for m in MATCHES.iter() {
        let keys = cam_plan(m);
        let stop = m.clock.bar / 16.0;
        for turn in turn_shots(m) {
            // the view the aim's glide ends on: its shooter and its target
            let aim = (keys.iter())
                .find(|k| k.t > turn.t_aim && k.t < turn.t_one)
                .expect("the aim's key");
            let me = &m.balls[turn.ball.expect("a shooter")];
            let target = turn.aim.as_ref().map(|a| [a.x, a.y]);
            for p in [Some([me.x, me.y]), target].into_iter().flatten() {
                assert!(clear(aim.view(), p), "{}: turn {}'s aim at {p:?}", name(m), turn.n);
            }
            aims += 1;
            // the punch, done: its landing
            if let Some(p) = landing(m, turn) {
                let view = cam_at(&keys, turn.t_one + stop);
                assert!(clear(view, p), "{}: turn {}'s punch on {p:?}", name(m), turn.n);
                punches += 1;
            }
        }
        // the K.O.'s close-up, held to the last bar where the K.O. leaves it the time
        if let Some((by, _, _)) = ko_shooter(m) {
            let view = cam_at(&keys, f64::from(m.clock.bars - 1) * m.clock.bar);
            if view.2 == Z_KO {
                let b = &m.balls[by];
                assert!(clear(view, [b.x, b.y]), "{}: the K.O.'s close-up", name(m));
                kos += 1;
            }
        }
    }
    assert!(
        aims > 100 && punches > 100 && kos >= 10,
        "{aims} aims, {punches} punches, {kos} close-ups"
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

#[test]
fn first_frame_is_the_whole_page() {
    let pic = picture(2);
    let m = pic.record();
    let cover = pic.cover_frame();
    assert_eq!((cover.w, cover.h, cover.c), (W, H, 3));
    assert!(cover == pic.frame(0));
    // under the line-up card: at zoom 0.5 the page fills the screen across, from 160 to 480 down, the desk above and
    // below it; the light leaves what lies round the page far darker than the page
    let view = pic.camera(0.0);
    assert_eq!(view, WHOLE);
    {
        let (frame, _) = pic.draw(picture_time(m, 0.0), view);
        let median = |rows: Vec<usize>| {
            let mut lumas: Vec<f64> = (rows.into_iter())
                .flat_map(|y| (0..W).map(move |x| (x, y)))
                .map(|(x, y)| luma(frame.px(x, y)))
                .collect();
            lumas.sort_by(f64::total_cmp);
            lumas[lumas.len() / 2]
        };
        let desk = median((0..H).filter(|&y| !(158..=481).contains(&y)).collect());
        let page = median((162..478).collect());
        assert!(desk <= page - 40.0, "the desk {desk}, the page {page}");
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
    let a = page_of(m, m.seed, true);
    let b = page_of(m, m.seed, true);
    let other = page_of(m, m.seed + 1, true);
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
    let m = pic.record();
    let (with_cover, bare) = (printed(&pic), page_of(m, m.seed, false));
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
            for (trace, &role) in turn.traces.iter().zip(&leaves(m, turn)) {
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

/// The cover is the line-up card (design 6.2, VS2, MN3): frame 0, at 30 fps as at 60, is the card over the whole page,
/// BAR FIGHT stamped on it in red; both teams under their names, side A's on the left, a row a ball in turn order (the
/// side the coin toss picked first takes 1, then the sides in turn, each side's balls in their order), numbered 1, 2,
/// 3 and on down the middle between them; VS under them; with a request, the requester's comment pinned over it all;
/// none of the match's screen. Over bar 1's last beat the balls fly from the card to their spots on the page.
#[test]
fn cover_frame_is_the_line_up() {
    // 1, 2, 3 and 4 a side
    for (k, request) in [(0, false), (13, true), (2, false), (3, true)] {
        let a = if request { request_art(30) } else { art(30) };
        let pic = picture_with(k, a.clone());
        let m = pic.record();
        let (cover, log) = pic.frame_logged(0);
        assert!(cover == pic.cover_frame());
        assert!(
            picture_with(k, BarArt { fps: 60, ..a }).frame(0) == cover,
            "{}: at 60 fps",
            name(m)
        );
        assert!(
            log.boxes.iter().all(|b| b.kind == Kind::Label && inside(b)),
            "{}: {:?}",
            name(m),
            log.boxes
        );
        for word in ["FLUTE", "CLARINET", "VS", "BAR FIGHT"] {
            let n = log.boxes.iter().filter(|b| b.info == word).count();
            assert_eq!(n, 1, "{}: {word}", name(m));
        }
        for (s, word) in ["FLUTE", "CLARINET"].into_iter().enumerate() {
            let b = labelled(&log, word).unwrap();
            assert_eq!((b.x0 + b.x1) / 2 < 180, s == 0, "{}: {word} on the wrong side", name(m));
        }
        let stamp = labelled(&log, "BAR FIGHT").unwrap();
        assert!(reds(&cover, stamp) > 150, "{}: the stamp is not red", name(m));
        // the turn order
        let teams = [Side::A, Side::B].map(|side| {
            let mut team: Vec<usize> = (0..m.balls.len()).filter(|&i| m.balls[i].side == side).collect();
            team.sort_by_key(|&i| m.balls[i].idx);
            team
        });
        let rows = &pic.screen.cards.lineup.rows;
        assert_eq!(rows.len(), m.balls.len(), "{}", name(m));
        let on_cover = shown(&pic, 0.0);
        assert_eq!(on_cover.len(), rows.len(), "{}: {on_cover:?}", name(m));
        let mut above = f64::NEG_INFINITY;
        for (j, row) in rows.iter().enumerate() {
            let side = if j % 2 == 0 { m.opener } else { m.opener.other() };
            assert_eq!(row.ball, teams[side.index()][j / 2], "{}: row {j}", name(m));
            let number = labelled(&log, &(j + 1).to_string()).unwrap_or_else(|| panic!("{}: no {}", name(m), j + 1));
            assert!(
                f64::from(number.x0 + number.x1) / 2.0 - 180.0 <= 1.0,
                "{}: {number:?}",
                name(m)
            );
            assert!(
                f64::from(number.x0 + number.x1) / 2.0 - 180.0 >= -1.0,
                "{}: {number:?}",
                name(m)
            );
            let (x, y) = row.at;
            assert!(
                f64::from(number.y0) <= y && y <= f64::from(number.y1),
                "{}: {number:?} beside {y}",
                name(m)
            );
            assert!(y > above && y > f64::from(stamp.y1), "{}: row {j} at {y}", name(m));
            above = y;
            // the ball on its side of the numbers, clear of them, drawn by the kit on its spot as big as its row
            let r = f64::from(row.r);
            assert!(
                (side == Side::A && x + r < f64::from(number.x0)) || (side == Side::B && x - r > f64::from(number.x1))
            );
            let ball = (on_cover.iter())
                .find(|s| s.ball == row.ball)
                .unwrap_or_else(|| panic!("{}: row {j}'s ball is not drawn", name(m)));
            assert!(
                ball.on_card
                    && bf_core::dmath::hypot(ball.s.0 - x, ball.s.1 - y) <= 1e-6
                    && (ball.rp - r).abs() <= 1e-6,
                "{}: row {j}'s ball is drawn as {ball:?}",
                name(m)
            );
        }
        let vs = labelled(&log, "VS").unwrap();
        assert!(f64::from(vs.y0) > above, "{}: VS over the rows", name(m));
        if request {
            let said = pic.art().request.as_ref().unwrap().comment();
            let chat = labelled(&log, said).unwrap_or_else(|| panic!("{}: no comment", name(m)));
            assert!(chat.y1 <= stamp.y0, "{}: the comment is not on top", name(m));
        }
        // in the middle of the flight, each ball halfway from its card spot to its spot on the page and from its size
        // on the card to its size there, where the kit draws it
        let bar = m.clock.bar;
        let t = bar - bar / 8.0;
        let view = pic.camera(t);
        let flight = shown(&pic, t);
        for (j, row) in rows.iter().enumerate() {
            let b = &m.balls[row.ball];
            let (px, py) = to_screen(view, b.x, b.y);
            let half = ((row.at.0 + px) / 2.0, (row.at.1 + py) / 2.0);
            let r = (f64::from(row.r) + balls::drawn_r(view.2)) / 2.0;
            let (c, rp, shows) = (pic.screen.cards.ball_at(&pic, row, t, view))
                .unwrap_or_else(|| panic!("{}: ball {j} is not flying at {t}", name(m)));
            let off = |c: (f64, f64)| bf_core::dmath::hypot(c.0 - half.0, c.1 - half.1);
            assert!(
                off(c) <= 1e-6 && (rp - r).abs() <= 1e-6 && shows == 1.0,
                "{}: ball {j} is at {c:?}, {rp:.2} round, in the middle of its flight, not at {half:?} and {r:.2}",
                name(m)
            );
            let ball = (flight.iter())
                .find(|s| s.ball == row.ball)
                .unwrap_or_else(|| panic!("{}: ball {j} is not drawn at {t}", name(m)));
            assert!(
                ball.on_card && off(ball.s) <= 1e-6 && (ball.rp - r).abs() <= 1e-6,
                "{}: ball {j} is drawn as {ball:?} in the middle of its flight",
                name(m)
            );
        }
    }
}

/// The line-up card plays with the music (design 7, OP1): each ball's number turns gold and its ball swells from the
/// moment the music plays its note, and VS on its own; at the times the art gives (as the music plays them, through
/// the band's swing), else on the straight sixteenths of `time::opening`. The cover, frame 0, shows none.
#[test]
fn the_line_up_plays_with_the_music() {
    for (k, per) in [(0, 1u8), (13, 2), (2, 3), (3, 4)] {
        let m = &MATCHES[k];
        let bar = m.clock.bar;
        let straight = OpeningTimes::straight(per, bar);
        let o = bf_barfight::time::opening(per);
        let s16 = bar / 16.0;
        assert_eq!(
            straight.notes,
            o.notes.iter().map(|&s| f64::from(s) * s16).collect::<Vec<f64>>()
        );
        assert_eq!(straight.vs, f64::from(o.vs) * s16);
        // swung: the second of each pair of notes a third of a sixteenth late, VS a little late
        let swung = OpeningTimes {
            notes: (straight.notes.iter().enumerate())
                .map(|(j, &t)| if j % 2 == 1 { t + s16 / 3.0 } else { t })
                .collect(),
            vs: straight.vs + s16 / 4.0,
        };
        for given in [None, Some(swung)] {
            let pic = picture_with(
                k,
                BarArt {
                    opening: given.clone(),
                    ..art(30)
                },
            );
            let times = given.unwrap_or_else(|| straight.clone());
            let lu = &pic.screen.cards.lineup;
            assert_eq!(lu.vs, times.vs);
            // the card's words at `t`, on a plain page
            let words = |t: f64| {
                let (mut img, mut log) = (Img::filled(W, H, &[200, 180, 150]), DrawLog::new());
                pic.screen(&mut img, &mut log, t, pic.camera(t), None);
                (img, log)
            };
            for (j, row) in lu.rows.iter().enumerate() {
                assert_eq!(row.note, times.notes[j], "{}: row {j}", name(m));
                // the number gold, the ball past its radius by the layout
                let lit = |t: f64| {
                    let (img, log) = words(t);
                    let gold = golds(&img, labelled(&log, &row.number).unwrap());
                    let (c, r, _) = (pic.screen.cards.ball_at(&pic, row, t, pic.camera(t)))
                        .unwrap_or_else(|| panic!("{}: row {j}'s ball is not on the card at {t}", name(m)));
                    assert!(
                        gold == 0 || gold > 20,
                        "{}: row {j}'s number is {gold} gold at {t}",
                        name(m)
                    );
                    // a swung note may still ring as the ball sets off
                    let flown = crate::config::ease((t / bar - 0.75) * 4.0);
                    let off = bf_core::dmath::hypot(c.0 - row.at.0, c.1 - row.at.1);
                    assert!(
                        off <= 400.0 * flown,
                        "{}: row {j}'s ball is {off:.2} off at {t}",
                        name(m)
                    );
                    (gold > 20, r / f64::from(row.r))
                };
                let at = times.notes[j];
                let swells = |t: f64, by: f64, what: &str| {
                    let (gold, r) = lit(t);
                    assert_eq!(gold, by > 1.0, "{}: row {j} {what}: its number", name(m));
                    assert!(
                        (r - by).abs() < 0.02,
                        "{}: row {j} {what}: its ball at {r:.3} of its radius, not {by}",
                        name(m)
                    );
                };
                if at > 0.0 {
                    swells(at - 1e-6, 1.0, "before its note");
                    swells(at, 1.3, "on its note");
                } else {
                    swells(0.0, 1.0, "on the cover");
                    swells(1e-3, 1.3, "on its note");
                }
                swells(at + bar / 8.0, 1.0, "an eighth on");
                // a swung note waits for the music
                if at > straight.notes[j] {
                    swells(straight.notes[j], 1.0, "too soon");
                }
            }
            // VS stands 35 pixels high in cream, and swells and turns gold on its note
            let vs = |t: f64| {
                let (img, log) = words(t);
                let b = labelled(&log, "VS").unwrap();
                (golds(&img, b), b.y1 - b.y0)
            };
            let (gold, high) = vs(times.vs - 1e-6);
            assert_eq!(gold, 0, "{}: VS before its note", name(m));
            assert!((35..=42).contains(&high), "{}: VS is {high} high", name(m));
            let (gold, big) = vs(times.vs);
            assert!(
                gold > 100 && big >= high + 4,
                "{}: VS on its note: {gold} gold, {big} high",
                name(m)
            );
            if times.vs > straight.vs {
                assert_eq!(vs(straight.vs), (0, high), "{}: VS too soon", name(m));
            }
        }
        // on a frame: the kit draws the ball as the layout has it, swollen on its note
        let pic = picture_with(k, art(30));
        let row = &pic.screen.cards.lineup.rows[1];
        let ball = (shown(&pic, row.note).into_iter())
            .find(|s| s.ball == row.ball && s.on_card)
            .unwrap_or_else(|| panic!("{}: row 1's ball is not on the card", name(m)));
        assert!((ball.rp - 1.3 * f64::from(row.r)).abs() < 1e-6, "{}: {ball:?}", name(m));
    }
}

/// The winner card over the victory bars (design 6.2, WN2): on its panels the winning side's name and WINS!, every ball
/// of the side in its order with the damage it did to the other side under it, its colour on each ball still standing,
/// a gold star over the top scorer; with a request, CALLED IT or NOT TODAY to the requester and the end ask.
#[test]
fn winner_card_has_every_ball() {
    let (mut seen, mut fulls) = (0, 0);
    for (k, m) in MATCHES.iter().enumerate() {
        let Some(side) = m.winner else {
            continue;
        };
        let request = k % 2 == 0;
        let pic = picture_with(k, if request { request_art(30) } else { art(30) });
        // (a K.O. in the last bar leaves no time for it)
        let Some((v0, v1)) = pic.screen.times.winner else {
            continue;
        };
        let t = (v0 + v1) / 2.0;
        let (img, log) = pic.at(t);
        let card: Vec<&Noted> = (log.boxes.iter())
            .filter(|b| b.kind == Kind::Panel && b.info == "winner card")
            .collect();
        assert!(!card.is_empty(), "{}: no winner card at {t}", name(m));
        assert!(card.iter().all(|b| inside(b)), "{}: {card:?}", name(m));
        let words: Vec<&Noted> = (log.boxes.iter())
            .filter(|b| b.kind == Kind::Label)
            .filter(|b| (card.iter()).any(|p| b.x0 >= p.x0 && b.x1 <= p.x1 && b.y0 >= p.y0 && b.y1 <= p.y1))
            .collect();
        let has = |w: &str| words.iter().any(|b| b.info == w);
        assert!(has(&pic.art().names[side.index()]) && has("WINS!"), "{}", name(m));
        let mut team: Vec<usize> = (0..m.balls.len()).filter(|&i| m.balls[i].side == side).collect();
        team.sort_by_key(|&i| m.balls[i].idx);
        let hits: Vec<&bf_barfight::Hit> = m.turns.iter().flat_map(|turn| &turn.hits).collect();
        let dealt: Vec<f64> = (team.iter())
            .map(|&i| {
                hits.iter()
                    .filter(|h| h.by == i && m.balls[h.ball].side != side)
                    .map(|h| h.damage)
                    .sum()
            })
            .collect();
        let mut damages: Vec<&Noted> = words
            .iter()
            .copied()
            .filter(|b| b.info.bytes().all(|c| c.is_ascii_digit()))
            .collect();
        damages.sort_by_key(|b| b.x0);
        let shown: Vec<String> = dealt.iter().map(|d| (d.round() as i64).to_string()).collect();
        assert_eq!(
            damages.iter().map(|b| b.info.clone()).collect::<Vec<String>>(),
            shown,
            "{}",
            name(m)
        );
        let full = pic.screen.times.winner_card(t) == 1.0;
        fulls += usize::from(full);
        let top = (0..team.len()).fold(0, |best, j| if dealt[j] > dealt[best] { j } else { best });
        let wins = labelled(&log, "WINS!").unwrap();
        for (j, (&ball, b)) in team.iter().zip(&damages).enumerate().filter(|_| full) {
            // the ball over its damage, in the side's colour while it stands and greyed once it has popped
            let cx = (b.x0 + b.x1) / 2;
            let own = count(
                &img,
                [cx - 19, b.y0 - 46, cx + 20, b.y0],
                pic.art().colors[side.index()],
            );
            let stands = pic.scene.lives.popped(ball).is_none();
            assert!(
                if stands { own > 600 } else { own < 60 },
                "{}: ball {j} ({}) shows {own} pixels of its colour",
                name(m),
                if stands { "standing" } else { "popped" }
            );
            // the star over the top scorer's, and no other
            let stars = golds(&img, &boxed([cx - 9, wins.y1, cx + 10, b.y0 - 38]));
            assert_eq!(
                stars > 30,
                j == top,
                "{}: ball {j} of {}, top {top}: {stars} gold pixels over it",
                name(m),
                team.len()
            );
            // and its damage in gold, the others' not
            assert_eq!(golds(&img, b) > 20, j == top, "{}: ball {j}'s damage", name(m));
        }
        if request {
            let pick = &pic.art().names[0];
            let word = if pic.art().names[side.index()] == *pick {
                "CALLED IT"
            } else {
                "NOT TODAY"
            };
            assert!(words.iter().any(|b| b.info.starts_with(word)), "{}: no {word}", name(m));
            assert!(
                has("WANT A FIGHT?") && has("COMMENT YOUR MATCH-UP"),
                "{}: no end ask",
                name(m)
            );
        }
        seen += 1;
    }
    assert!(seen >= 10 && fulls >= 10, "{seen} winners, {fulls} cards in full");
}

/// The winner card stays up from the victory until the line-up card comes back (R43): it comes with the victory as the
/// music plays it (`time::victory_bar`, and half a bar after the K.O. at the soonest) and stands whole over the K.O.'s
/// close-up, through the victory bars and the bars after them, until the line-up card's return starts, going over the
/// eighth before it. So from the card's first eighth on every frame shows one of the two cards whole, but within an
/// eighth of the return, where the one goes and then the other comes; no stretch after the victory shows the close-up
/// alone.
#[test]
fn the_winner_card_stays_until_the_line_up() {
    let (mut cards, mut after) = (0, 0);
    for (k, m) in MATCHES.iter().enumerate() {
        let Some(t_ko) = m.t_ko.filter(|_| m.winner.is_some()) else {
            continue;
        };
        let pic = picture(k);
        let times = &pic.screen.times;
        // (a K.O. in the last bar leaves no time for it)
        let Some((from, until)) = times.winner else {
            continue;
        };
        cards += 1;
        let bar = m.clock.bar;
        let v = bf_barfight::time::victory_bar(t_ko, &m.clock) as f64 * bar;
        assert_eq!((from, until), (v.max(t_ko + bar / 2.0), times.leaves), "{}", name(m));
        let fps = f64::from(pic.fps());
        let e = bar / 8.0;
        for f in ((from + e) * fps).ceil() as usize..pic.nf() {
            let t = f as f64 / fps;
            let (winner, line_up) = (times.winner_card(t), times.sheet(t));
            assert!(
                winner == 1.0 || line_up == 1.0 || (t - until).abs() < e,
                "{} at {t}: the winner card at {winner}, the line-up card at {line_up}",
                name(m)
            );
            if (t - until).abs() < e {
                assert!(
                    (t < until && winner > 0.0) || (t > until && line_up > 0.0) || t == until,
                    "{} at {t}: the winner card at {winner}, the line-up card at {line_up}",
                    name(m)
                );
            }
        }
        // a beat after the victory's two bars, where the band plays on under the K.O.'s close-up
        let t = ((v + 2.25 * bar) * fps).ceil() / fps;
        if t < times.last {
            let log = pic.log_at(t);
            assert!(
                (log.boxes.iter()).any(|b| b.kind == Kind::Panel && b.info == "winner card"),
                "{}: no winner card at {t}",
                name(m)
            );
            assert_eq!(pic.camera(t).2, Z_KO, "{}: no close-up under the card at {t}", name(m));
            after += 1;
        }
    }
    assert!(
        cards >= 10 && after >= 5,
        "{cards} winner cards, {after} with bars after the victory"
    );
}

/// The top bar reads the record (design 6.2, TB2): each side's panel is an ink panel, and after each turn its total is
/// its balls' HP as the record has it (0 once its last ball has popped); the shooter's bar is edged red through its
/// turn, the other side's not; and a side fires only a special whose pill is lit (or that the damage going off at that
/// very aim made ready), whose pill is boxed in cream from the aim to the turn's end and goes out then.
#[test]
fn top_bar_reads_the_record() {
    let (mut totals, mut edges, mut fired) = (0, 0, 0);
    for k in [0, 3, 13, 20, 49] {
        let pic = picture(k);
        let m = pic.record();
        let screen = |t: f64| pic.screen.times.match_screen(t) == 1.0;
        // the top bar alone, on a plain page
        let bar = |t: f64| {
            let (mut img, mut log) = (Img::filled(W, H, &[200, 180, 150]), DrawLog::new());
            pic.screen.hud.top_bar(&mut img, &mut log, &pic, t, 1.0);
            (img, log)
        };
        // the words on the side's panel
        let plate = |log: &DrawLog, s: usize| -> Vec<Noted> {
            let (x0, x1) = if s == 0 { (20, 176) } else { (184, 340) };
            (log.boxes.iter())
                .filter(|b| b.kind == Kind::Label && b.x0 >= x0 && b.x1 <= x1 && b.y1 <= 146)
                .cloned()
                .collect()
        };
        for turn in &m.turns {
            let t = turn.t_end - 1e-3;
            if screen(t) {
                let log = pic.log_at(t);
                for (s, side) in [Side::A, Side::B].into_iter().enumerate() {
                    let hp: f64 = (0..m.balls.len())
                        .filter(|&i| m.balls[i].side == side)
                        .map(|i| turn.hp[i])
                        .sum();
                    let want = if hp <= 0.0 { 0 } else { (hp.round() as i64).max(1) };
                    let total = plate(&log, s)
                        .into_iter()
                        .find(|b| b.info.bytes().all(|c| c.is_ascii_digit()));
                    assert_eq!(
                        total.map(|b| b.info),
                        Some(want.to_string()),
                        "{}: turn {} side {s}",
                        name(m),
                        turn.n
                    );
                    totals += 1;
                }
            }
            let Some(ball) = turn.ball else {
                continue;
            };
            let s = m.balls[ball].side.index();
            let t = turn.t_aim + 0.1;
            if screen(t) {
                let (img, _) = bar(t);
                // the rows just over the bars and just under them, where only the shooter's edge is red
                let red = |s: usize| -> usize {
                    let (x0, x1) = if s == 0 { (76, 174) } else { (186, 284) };
                    [[x0, 113, x1, 115], [x0, 129, x1, 131]]
                        .iter()
                        .map(|&[x0, y0, x1, y1]| reds(&img, &boxed([x0, y0, x1, y1])))
                        .sum()
                };
                assert!(red(s) > 20 && red(1 - s) == 0, "{}: turn {}'s shooter", name(m), turn.n);
                // each side's panel: an ink panel's edge at its corners
                for (x, y) in [(20, 100), (175, 100), (20, 145), (184, 100), (339, 100), (339, 145)] {
                    assert_eq!(img.px(x, y), PANEL_EDGE, "{}: the panel at ({x}, {y})", name(m));
                }
                edges += 1;
            }
            if let Play::Special { level, .. } = turn.play
                && screen(turn.t_aim - 1e-3)
            {
                let word = match level {
                    bf_barfight::kit::Level::Lv2 => "LV2",
                    bf_barfight::kit::Level::Lv3 => "LV3",
                    bf_barfight::kit::Level::Low => "LOW",
                };
                // the pill: how light it is, and whether a cream box runs all round it
                let pill = |t: f64| {
                    let (img, log) = bar(t);
                    let b = plate(&log, s).into_iter().find(|b| b.info == word).unwrap();
                    let [x0, y0, x1, y1] = [b.x0 - 3, b.y0 - 2, b.x1 + 3, b.y1 + 2];
                    let at = |x: i32, y: i32| luma(img.px(x as usize, y as usize));
                    let body: f64 = (y0..y1)
                        .flat_map(|y| (x0..x1).map(move |x| (x, y)))
                        .map(|(x, y)| at(x, y))
                        .sum();
                    let round = (x0 - 1..=x1)
                        .flat_map(|x| [(x, y0 - 1), (x, y1)])
                        .chain((y0 - 1..=y1).flat_map(|y| [(x0 - 1, y), (x1, y)]));
                    (
                        body / f64::from((x1 - x0) * (y1 - y0)),
                        round.into_iter().all(|(x, y)| at(x, y) > 200.0),
                    )
                };
                let turn_name = format!("{}: turn {}'s {word}", name(m), turn.n);
                // unless the damage that went off at the aim made it ready there
                let ready_before = !(m.unlocks.iter())
                    .any(|u| u.side == turn.side && u.level == level && (u.t - turn.t_aim).abs() < 1e-9);
                let (light, box_) = pill(turn.t_aim - 1e-3);
                assert!(
                    !box_ && (light > 90.0) == ready_before,
                    "{turn_name} just before the aim: {light}, boxed {box_}"
                );
                for t in [turn.t_aim + 1e-3, turn.t_one, turn.t_end - 1e-3] {
                    if screen(t) {
                        let (light, box_) = pill(t);
                        assert!(box_ && light > 90.0, "{turn_name} at {t}: {light}, boxed {box_}");
                    }
                }
                if screen(turn.t_end + 1e-3) {
                    let (light, box_) = pill(turn.t_end + 1e-3);
                    assert!(!box_ && light < 90.0, "{turn_name} once over: {light}, boxed {box_}");
                }
                fired += 1;
            }
        }
    }
    assert!(
        totals > 100 && edges > 50 && fired > 5,
        "{totals} totals, {edges} edges, {fired} specials"
    );
}

/// A damage number jumps off every hit that took HP (design 6.2): its value, white with an edge in the hitter's
/// colour, or red for friendly fire, in the hit impact look; the K.O. blow's is the K.O. number instead.
#[test]
fn numbers_show_every_hit() {
    let (mut shown, mut friendly) = (0, 0);
    for k in [0, 3, 13, 20, 49, 50, 53] {
        let pic = picture(k);
        let m = pic.record();
        let hits: Vec<&bf_barfight::Hit> = m
            .turns
            .iter()
            .flat_map(|turn| &turn.hits)
            .filter(|h| h.damage > 0.0)
            .collect();
        for h in &hits {
            if m.t_ko == Some(h.t) && h.popped {
                continue;
            }
            let t = h.t + 1.0 / 30.0;
            // alone on its ball for a while, its colours whole: the finished frame; elsewhere its words alone
            let alone = (hits.iter()).all(|o| std::ptr::eq(*o, *h) || o.ball != h.ball || (o.t - h.t).abs() > 0.8);
            let (img, log) = if alone {
                let (img, log) = pic.at(t);
                (Some(img), log)
            } else {
                (None, pic.log_at(t))
            };
            let want = format!("-{}", crate::bold::hits::shown(h.damage, 1.0));
            // the newest of that value (the numbers are drawn in time order)
            let b = (log.boxes.iter().rev())
                .find(|b| b.kind == Kind::Label && b.info == want)
                .unwrap_or_else(|| panic!("{}: no {want} at {t}", name(m)));
            assert!(inside(b), "{}: {b:?}", name(m));
            if let Some(img) = img {
                let box_ = [b.x0, b.y0, b.x1, b.y1];
                let (white, red) = (count(&img, box_, [255, 252, 244]), count(&img, box_, [255, 59, 48]));
                if h.friendly {
                    assert!(red > 20 && white == 0, "{}: friendly {want} at {t}", name(m));
                    friendly += 1;
                } else {
                    let edge = pic.art().colors[m.balls[h.by].side.index()];
                    let edged = count(&img, box_, edge);
                    assert!(
                        white > 20 && red == 0 && edged > 10,
                        "{}: {want} at {t}: {white} white, {red} red, {edged} edge",
                        name(m)
                    );
                }
            }
            shown += 1;
        }
    }
    assert!(shown > 100 && friendly > 0, "{shown} numbers, {friendly} friendly");
}

/// The video loops (design 6.2, 7): over the last bar the line-up card comes back, the balls still on the page flying
/// home to it and the popped ones standing on it again, so the last frame meets the first: their mean absolute
/// difference under 6, and in fact none (the same card over the same view, hiding what the match did to the page),
/// at 30 and 60 fps, with and without a request, after a K.O. or none.
#[test]
fn last_frame_meets_first() {
    for (k, request) in [(0, true), (1, false), (3, false), (4, true), (7, false), (47, true)] {
        for fps in [30, 60] {
            let pic = picture_with(k, if request { request_art(fps) } else { art(fps) });
            let (first, last) = (pic.frame(0), pic.frame(pic.nf() - 1));
            let diff: f64 = (first.data.iter().zip(&last.data))
                .map(|(a, b)| f64::from(a.abs_diff(*b)))
                .sum();
            let mad = diff / first.data.len() as f64;
            assert!(
                mad < 6.0,
                "{} at {fps} fps: the last frame is {mad} from the first",
                name(&MATCHES[k])
            );
            assert!(
                first == last,
                "{} at {fps} fps: the last frame is {mad} from the first",
                name(&MATCHES[k])
            );
        }
    }
}
