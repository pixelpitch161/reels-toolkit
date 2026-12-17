//! The page's tests: the follow cam's rules and the hit stop on real matches (every kit, 1 to 4 a side, 24 to 44 bars,
//! played with their traces), the shot's head, and the picture's frames.

use std::sync::{Arc, LazyLock};

use std::collections::BTreeSet;

use bf_barfight::kit::{Form, KITS, Kit, kit};
use bf_barfight::page::{BALL_R, PAGE_H, PAGE_W, PieceKind};
use bf_barfight::{Match, Play, Setup, Side, Turn, run};
use bf_core::fightfile::BarSettings;
use bf_core::turns::Clock;

use super::camera::{WHOLE, Z_KO, Z_MAX, Z_MIN, landing, lands, to_page, to_screen};
use super::*;
use crate::config::{FPS, H, NF, SAFE, W};
use crate::ui::Kind;

/// The tempos the sample is played at: 24, 26, 30, 32, 36, 40 and 44 bars (never 25, which has no K.O. turn).
const TEMPOS: [f64; 7] = [96.0, 104.0, 118.0, 126.0, 140.0, 156.0, 172.0];

/// Matches the sample adds by hand (side A, side B, balls a side, tempo, seed), for what the rest may miss.
const EXTRA: [(&str, &str, u8, f64, u64); 8] = [
    // a K.O. at the aim (a trap goes off), chains, a special on every ball
    ("PIANO", "ALTO SAX", 3, 140.0, 1130),
    // a K.O. at the aim, at 24 bars
    ("BASS DRUM", "BARITONE HORN", 1, 96.0, 1252),
    // beams, a swarm, every ball, a K.O. at the aim
    ("SUB-CONTRABASS SAX", "BASS TRUMPET", 1, 126.0, 1528),
    // chains, a fan, a wave, every ball, the K.O. on the one's eighth after
    ("ACOUSTIC", "ALTO SAX", 4, 104.0, 1099),
    // lost turns, then a K.O.
    ("CLARINET", "BAGPIPES", 1, 172.0, 1160),
    // the K.O. on the hit bar's fifth eighth
    ("CELLO", "ALTO SAX", 3, 156.0, 1110),
    ("BASSOON", "SYNTH", 4, 140.0, 1011),
    // tricks and a crash
    ("SOPRILLO SAX", "DRUMS", 1, 104.0, 1036),
];

/// The sample: each kit against another, 1 to 4 a side round the tempos, then [`EXTRA`].
static MATCHES: LazyLock<Vec<Match>> = LazyLock::new(|| {
    let n = KITS.len();
    let paired = (0..n).map(|i| {
        let (balls, bpm) = ((i % 4) as u8 + 1, TEMPOS[i % TEMPOS.len()]);
        play(&KITS[i], &KITS[(7 * i + 11) % n], balls, bpm, 1000 + i as u64)
    });
    let extra =
        (EXTRA.iter()).map(|&(a, b, balls, bpm, seed)| play(kit(a).expect(a), kit(b).expect(b), balls, bpm, seed));
    paired.chain(extra).collect()
});

/// The match of `a` against `b`, `balls` a side, at `bpm`, from `seed`, its traces kept.
fn play(a: &'static Kit, b: &'static Kit, balls: u8, bpm: f64, seed: u64) -> Match {
    let setup = Setup {
        names: [a.fighter.to_string(), b.fighter.to_string()],
        kits: [a, b],
        bar: BarSettings {
            balls,
            ..BarSettings::DEFAULT
        },
        clock: Clock::of_tempo(bpm),
        handicap: [1.0, 1.0],
        dmg_scale: 1.0,
        seed,
    };
    run(&setup, true)
}

/// The match's name, for messages.
fn name(m: &Match) -> String {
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
fn ko_shooter(m: &Match) -> Option<(usize, f64, &Turn)> {
    let (t_ko, n) = (m.t_ko?, m.ko_turn?);
    let turn = m.turns.iter().find(|turn| turn.n == n)?;
    let by = (turn.hits.iter().rev())
        .find(|h| h.popped && h.t == t_ko)
        .map(|h| h.by)
        .or(turn.ball)?;
    Some((by, t_ko, turn))
}

/// The turns of the match in which a ball shot (not a lost turn, nor a K.O. at the aim).
fn turn_shots(m: &Match) -> impl Iterator<Item = &Turn> {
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

/// Whether the screen box (`x0`, `y0`, `x1`, `y1`) is inside the safe zone.
fn in_safe([x0, y0, x1, y1]: [f64; 4]) -> bool {
    let (sx0, sy0, sx1, sy1) = SAFE;
    let e = 1e-6;
    x0 >= f64::from(sx0) - e && y0 >= f64::from(sy0) - e && x1 <= f64::from(sx1) + e && y1 <= f64::from(sy1) + e
}

/// The middle of the safe zone, on the screen.
fn safe_middle() -> (f64, f64) {
    let (x0, y0, x1, y1) = SAFE;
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

/// The art the tests draw with: plain discs.
fn art(fps: u32) -> BarArt {
    BarArt {
        names: ["FLUTE".to_string(), "CLARINET".to_string()],
        colors: [[230, 60, 60], [60, 110, 230]],
        darks: [[120, 30, 30], [30, 55, 120]],
        sprites: [BallSprites::plain([230, 60, 60]), BallSprites::plain([60, 110, 230])],
        number_size: 1.0,
        request: None,
        fps,
    }
}

/// The picture of the sample's `k`th match at 30 fps.
fn picture(k: usize) -> BarPicture {
    BarPicture::new(Arc::new(MATCHES[k].clone()), art(30))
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

#[test]
fn loop_view_matches() {
    for m in MATCHES.iter() {
        let keys = cam_plan(m);
        let first = cam_at(&keys, 0.0);
        let last = cam_at(&keys, 61.0 - 1.0 / 30.0);
        assert_eq!(first, last, "{}", name(m));
        assert_eq!(first, WHOLE, "{}", name(m));
    }
    // the page through the same view at both ends (the line-up card, over both, makes the frames meet)
    let (pic, m) = (picture(0), &MATCHES[0]);
    let keys = cam_plan(m);
    let (first, last) = (
        cam_at(&keys, 0.0),
        cam_at(&keys, (pic.nf() - 1) as f64 / f64::from(FPS)),
    );
    assert!(
        pic.paper.view(first) == pic.paper.view(last),
        "the page differs at the ends"
    );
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
        assert!(
            pic.frame(f) == pic.draw(turn.t_one, view).0,
            "frame {f} is not the page at the one"
        );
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
            // on the shooter: whole in the safe zone, in its middle as near as the page's edge lets it (the page's
            // edge on the screen's edge), or as near as keeps it in the safe zone (on the safe zone's edge)
            let ball = &m.balls[by];
            let (sx, sy) = to_screen(view, ball.x, ball.y);
            let r = BALL_R * Z_KO;
            assert!(
                in_safe([sx - r, sy - r, sx + r, sy + r]),
                "{}: ball {by} at ({sx}, {sy}) is not all in the safe zone",
                name(m)
            );
            let (mx, my) = safe_middle();
            let (half_w, half_h) = (W as f64 / 2.0 / Z_KO, H as f64 / 2.0 / Z_KO);
            let edge_x = (view.0 - half_w).abs() < 1e-9 || (view.0 - (PAGE_W - half_w)).abs() < 1e-9;
            let edge_y = (view.1 - half_h).abs() < 1e-9 || (view.1 - (PAGE_H - half_h)).abs() < 1e-9;
            let (sx0, sy0, sx1, sy1) = SAFE;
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

/// At each aim the camera frames the shooter and its target ring (as big as the shot's reach) into the safe zone
/// (R35); only where the two lie too far apart to fit in it even at the whole page's zoom are they on the screen
/// round it, as far as they lie on the page.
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
            let (x0, y0, x1, y1) = SAFE;
            if b[2] - b[0] <= f64::from(x1 - x0) && b[3] - b[1] <= f64::from(y1 - y0) {
                assert!(
                    in_safe(b),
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
        "{too_wide} of {aims} aims too wide for the safe zone"
    );
}

/// On the one the camera's punch lands on the landing, which is in the safe zone as the punch starts (for a wide
/// special, framed whole at its aim, where its aim fits in it) and when it is done (R35).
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
                in_safe([sx, sy, sx, sy])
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
/// and in the safe zone in all but a few follows (R35).
#[test]
fn the_head_stays_on_screen() {
    let (mut follows, mut out_of_safe) = (0, 0);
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
            let mut safe = true;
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
            }
            if !safe {
                out_of_safe += 1;
            }
        }
    }
    assert!(
        follows > 0 && out_of_safe * 20 <= follows,
        "{out_of_safe} of {follows} follows leave the safe zone"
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
    let frame = pic.cover_frame();
    assert_eq!((frame.w, frame.h, frame.c), (W, H, 3));
    assert!(frame == pic.frame(0));
    // at zoom 0.5 the page fills the screen across, from 160 to 480 down; the desk above and below
    for y in (0..H).filter(|&y| !(158..=481).contains(&y)) {
        for x in 0..W {
            assert_eq!(frame.px(x, y), &DESK, "({x}, {y})");
        }
    }
    let (mut sum, mut n) = ([0.0; 3], 0.0);
    for y in 162..478 {
        for x in 2..W - 2 {
            for (s, &v) in sum.iter_mut().zip(frame.px(x, y)) {
                *s += f64::from(v);
            }
            n += 1.0;
        }
    }
    let mean = sum.map(|s| s / n);
    for (k, (&v, &p)) in mean.iter().zip(&PAPER).enumerate() {
        // paper, a little darker for the staves, the clefs and the cover
        assert!(v <= f64::from(p) && v > f64::from(p) - 30.0, "channel {k}: {v}");
    }
}

#[test]
fn frames_are_pure() {
    let pic = picture(3);
    let picks = [900, 0, 1500, 37, 900, pic.nf() - 1, 37];
    let first: Vec<Rgb8> = picks.iter().map(|&f| pic.frame(f)).collect();
    // in any order, again, and from a second picture of the same match
    let again = BarPicture::new(Arc::new(MATCHES[3].clone()), art(30));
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
    assert_eq!(BarPicture::new(m.clone(), art(30)).nf(), 1830);
    assert_eq!(BarPicture::new(m, art(60)).nf(), 3660);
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

/// The printed page as the shots left it at the picture's time `p` through `view`, `printed` the paper through `view`:
/// its holes and its written cover, without the marks, the balls or the shots.
fn page_layer(pic: &BarPicture, printed: &Rgb8, p: f64, view: (f64, f64, f64)) -> Rgb8 {
    let mut img = printed.clone();
    pic.scene.page.draw(&mut img, &Draw { pic, p, view });
    img
}

/// A colour's lightness, its luma (Rec. 601): 0 to 255, the ink 28.6 and the paper 236.3.
fn luma(c: &[u8]) -> f64 {
    0.299 * f64::from(c[0]) + 0.587 * f64::from(c[1]) + 0.114 * f64::from(c[2])
}

/// How much lighter than the ink a bitten note shows at least, in levels of luma (the paper is 208 lighter than the
/// ink), and how much darker than the paper at least, so its smudge keeps the opened way in sight.
const SMUDGE_OVER_INK: f64 = 130.0;
const SMUDGE_UNDER_PAPER: f64 = 15.0;

/// Whether `c` is within one level of `want` in each channel.
fn about(c: &[u8], want: &[u8]) -> bool {
    c.iter().zip(want).all(|(&a, &b)| a.abs_diff(b) <= 1)
}

/// A screen pixel well inside the hole `h` through `view` (within 0.6 of its radius of its middle, where its torn edge
/// cannot reach) that shows a note's ink with ink all round it in `before`, off the staves' lines: the nearest the
/// middle.
fn inside_on_ink(before: &Rgb8, view: (f64, f64, f64), h: &shots::Hole) -> Option<(usize, usize)> {
    let (cx, cy) = to_screen(view, h.x, h.y);
    let r = 0.6 * h.r * view.2;
    let (x0, x1) = (
        (cx - r).floor().max(1.0) as usize,
        ((cx + r).ceil() as usize).min(W - 2),
    );
    let (y0, y1) = (
        (cy - r).floor().max(1.0) as usize,
        ((cy + r).ceil() as usize).min(H - 2),
    );
    let mut best: Option<(f64, usize, usize)> = None;
    for sy in y0..=y1 {
        for sx in x0..=x1 {
            let (dx, dy) = (sx as f64 + 0.5 - cx, sy as f64 + 0.5 - cy);
            let d2 = dx * dx + dy * dy;
            if d2 > r * r || best.is_some_and(|(b, _, _)| b <= d2) {
                continue;
            }
            let inked = (sy - 1..=sy + 1).all(|j| (sx - 1..=sx + 1).all(|i| before.px(i, j) == INK.as_slice()));
            let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
            if inked && !paper::near_a_line(x, y, 2.5) {
                best = Some((d2, sx, sy));
            }
        }
    }
    best.map(|(_, sx, sy)| (sx, sy))
}

/// Each kit against TUBA, two balls a side: frames at its first shot's and each of its specials' aim, flight, hit
/// and after draw without a panic, the same twice and from a second picture of the same match; a special names itself
/// in its banner through its aim bar (its words a label on the banner's panel), every word and panel drawn stays in
/// the safe zone, and no caption lies over a panel or a label.
#[test]
fn every_fighter_draws() {
    let tuba = kit("TUBA").expect("TUBA");
    let (mut turns, mut forms) = (0, BTreeSet::new());
    for (i, k) in KITS.iter().enumerate() {
        let m = Arc::new(play(k, tuba, 2, TEMPOS[i % TEMPOS.len()], 3000 + i as u64));
        let (pic, again) = (BarPicture::new(m.clone(), art(30)), BarPicture::new(m.clone(), art(30)));
        let eighth = m.clock.bar / 8.0;
        let first = turn_shots(&m).find(|turn| turn.side == Side::A && turn.play == Play::Shot);
        let fired = turn_shots(&m).filter(|turn| turn.side == Side::A && matches!(turn.play, Play::Special { .. }));
        for turn in first.into_iter().chain(fired) {
            turns += 1;
            if let Play::Special { form, .. } = &turn.play {
                forms.insert(format!("{form:?}"));
            }
            let flight = (turn.t_aim + turn.t_one) / 2.0 + eighth;
            for p in [turn.t_aim + eighth, flight, turn.t_one, turn.t_one + 3.0 * eighth] {
                let view = cam_at(pic.cam_keys(), p);
                let (img, log) = pic.draw(p, view);
                assert!(
                    pic.draw(p, view) == (img.clone(), log.clone()),
                    "{}: turn {} at {p}",
                    name(&m),
                    turn.n
                );
                assert!(
                    again.draw(p, view) == (img, log.clone()),
                    "{}: turn {} at {p}",
                    name(&m),
                    turn.n
                );
                for b in &log.boxes {
                    let inside = [b.x0, b.y0, b.x1, b.y1].map(f64::from);
                    assert!(in_safe(inside), "{}: turn {}: {b:?}", name(&m), turn.n);
                }
                // as bf-export's safe-zone check reads the log: no caption lies over a panel or a label
                for c in log.boxes.iter().filter(|b| b.kind == Kind::Caption) {
                    for o in log.boxes.iter().filter(|b| b.kind != Kind::Caption) {
                        let over = c.x0 < o.x1 && o.x0 < c.x1 && c.y0 < o.y1 && o.y0 < c.y1;
                        assert!(!over, "{}: turn {} at {p}: {c:?} over {o:?}", name(&m), turn.n);
                    }
                }
                if let (Play::Special { name: called, .. }, true) = (&turn.play, p < turn.t_one) {
                    let label = |b: &&crate::ui::Noted| b.kind == Kind::Label && b.info == *called;
                    let words = log.boxes.iter().find(label);
                    let plate = log
                        .boxes
                        .iter()
                        .find(|b| b.kind == Kind::Panel && b.info == "special banner");
                    let named = match (words, plate) {
                        (Some(w), Some(b)) => b.x0 <= w.x0 && b.y0 <= w.y0 && w.x1 <= b.x1 && w.y1 <= b.y1,
                        _ => false,
                    };
                    assert!(named, "{}: turn {} at {p}: no banner for {called}", name(&m), turn.n);
                }
            }
        }
    }
    assert!(
        turns > KITS.len() && forms.len() >= 12,
        "{turns} turns, forms {forms:?}"
    );
}

/// A hole stays, and shows the paper where it took a note's ink: a pixel well inside a bite that opened cover, where
/// the note's ink was all round it just before the bite (off the staves' lines), turns from the ink to the bitten
/// page's colour there at the bite, and is that colour an eighth on, at its turn's end, at each later aim and at the
/// video's end: a smudge at least [`SMUDGE_OVER_INK`] levels of luma lighter than the ink and [`SMUDGE_UNDER_PAPER`]
/// darker than the paper. Where the bite passes beyond the notes (off the cover written before it, and two pixels and
/// more from any pixel where the printed cover's ink shows, which the page printed without its cover tells) nothing
/// changes as it bites. At the video's end the whole frame shows the smudge there too, away from the balls and the
/// marks.
#[test]
fn hole_stays() {
    let (ink_luma, paper_luma) = (luma(&INK), luma(&PAPER));
    let (mut holes, mut rewritten, mut seen, mut bare) = (0, 0, 0, 0);
    let (mut lightest, mut darkest) = (0.0_f64, 255.0_f64);
    for (n, m) in MATCHES.iter().enumerate() {
        let pic = picture(n);
        // the same page printed without its cover, to see where the cover's ink shows
        let uncovered = paper::Paper::new(m.seed, &[]);
        let end = picture_time(m, (pic.nf() - 1) as f64 / f64::from(FPS));
        let eighth = m.clock.bar / 8.0;
        let written: Vec<&bf_barfight::Write> = m.turns.iter().flat_map(|turn| &turn.writes).collect();
        let marks: Vec<&bf_barfight::Mark> = m.turns.iter().flat_map(|turn| &turn.marks).collect();
        for (i, h) in pic.scene.page.holes().iter().enumerate() {
            let near = |x: f64, y: f64, r: f64| (h.x - x) * (h.x - x) + (h.y - y) * (h.y - y) <= r * r;
            // where cover is written over it later (or still being written as it bites), the ink comes back
            if (written.iter())
                .any(|w| w.t >= h.t - m.clock.bar && near(w.piece.x, w.piece.y, paper::reach(&w.piece) + h.r + 4.0))
            {
                continue;
            }
            let view = (h.x, h.y, 1.0);
            let (printed, plain) = (pic.paper.view(view), uncovered.view(view));
            let layer = |p: f64| page_layer(&pic, &printed, p, view);
            let (before, at) = (layer(h.t - 1e-6), layer(h.t));
            // beyond the notes nothing changes: off the cover written before the bite, and two pixels and more from
            // any pixel the printed cover's ink shows on
            let inked = |sx: usize, sy: usize| printed.px(sx, sy) != plain.px(sx, sy);
            let near_ink = |sx: usize, sy: usize| (sy - 2..=sy + 2).any(|j| (sx - 2..=sx + 2).any(|i| inked(i, j)));
            let written_on = |x: f64, y: f64| written.iter().any(|w| w.t < h.t && w.piece.contains(x, y));
            let reach = h.r + 2.0;
            for sy in (320.0 - reach).floor() as usize..=(320.0 + reach).ceil() as usize {
                for sx in (180.0 - reach).floor() as usize..=(180.0 + reach).ceil() as usize {
                    let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
                    if near(x, y, reach) && !near_ink(sx, sy) && !written_on(x, y) {
                        bare += 1;
                        assert_eq!(
                            at.px(sx, sy),
                            before.px(sx, sy),
                            "{}: hole {i} at ({x}, {y}), beyond the notes",
                            name(m)
                        );
                    }
                }
            }
            // the ink taken away where a note was
            let Some((sx, sy)) = inside_on_ink(&before, view, h) else {
                continue;
            };
            holes += 1;
            // the bitten page's colour: printed cover's smudge, or written cover's
            let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
            let want: [u8; 3] = if written_on(x, y) {
                rewritten += 1;
                pic.paper.smudge(x, y).map(|v| (v + 0.5) as u8)
            } else {
                let c = pic.paper.bitten_view(view);
                let c = c.px(sx, sy);
                [c[0], c[1], c[2]]
            };
            let smudged = |c: &[u8], p: f64| {
                let l = luma(c);
                assert!(
                    about(c, &want) && l >= ink_luma + SMUDGE_OVER_INK && l <= paper_luma - SMUDGE_UNDER_PAPER,
                    "{}: hole {i} at {p}: {c:?} (luma {l:.1}) for the bitten page's {want:?}, which must be at least \
                     {SMUDGE_OVER_INK} lighter than the ink ({ink_luma:.1}) and {SMUDGE_UNDER_PAPER} darker than the \
                     paper ({paper_luma:.1})",
                    name(m)
                );
                l
            };
            let later = (m.turns.iter()).map(|turn| turn.t_aim).filter(|&t| t > h.t);
            let turn_end = (m.turns.iter())
                .find(|turn| turn.t_aim <= h.t && h.t < turn.t_end)
                .map(|turn| turn.t_end);
            for p in [h.t, h.t + eighth]
                .into_iter()
                .chain(turn_end)
                .chain(later)
                .chain([end])
            {
                let l = smudged(layer(p).px(sx, sy), p);
                (lightest, darkest) = (lightest.max(l), darkest.min(l));
            }
            // the whole frame at the end, away from the balls (their rests, domes and charges) and the marks
            let off = |ax: f64, ay: f64, r: f64| (ax - x) * (ax - x) + (ay - y) * (ay - y) > r * r;
            if m.balls.iter().all(|b| off(b.x, b.y, 1.6 * BALL_R + 2.0))
                && marks.iter().all(|mk| off(mk.x, mk.y, 1.25 * mk.r + 4.0))
            {
                seen += 1;
                smudged(pic.draw(end, view).0.px(sx, sy), end);
            }
        }
    }
    assert!(
        holes > 50 && seen > 20 && bare > 10_000,
        "{holes} holes ({rewritten} on written cover), {seen} seen whole, {bare} pixels beyond the notes; luma \
         {darkest:.1} to {lightest:.1}"
    );
}

/// The balls as they are at the picture's time `p` through `view` (their rests, pops and states), alone on plain paper.
fn balls_layer(pic: &BarPicture, p: f64, view: (f64, f64, f64)) -> Rgb8 {
    let mut img = Img::filled(W, H, &PAPER);
    balls::draw(&mut img, &Draw { pic, p, view });
    img
}

/// A pop leaves a rest: once a ball's ring has shattered (half a beat after the hit that popped it) the ball's colour
/// is gone from its spot and a quarter rest stands there in ink: down the spot's middle, nearly every row has ink on
/// it. So it is among the balls from then on, and in the whole frame at the video's end; before the hit the ball is
/// there.
#[test]
fn pop_leaves_a_rest() {
    let colors = art(30).colors;
    let mut pops = 0;
    for (k, m) in MATCHES.iter().enumerate() {
        let pic = picture(k);
        let end = picture_time(m, (pic.nf() - 1) as f64 / f64::from(FPS));
        for h in m.turns.iter().flat_map(|turn| &turn.hits).filter(|h| h.popped) {
            let b = &m.balls[h.ball];
            let col = colors[b.side.index()];
            let view = (b.x, b.y, 1.0);
            // the ball's colour on its spot (the screen's middle, the ball 22 pixels round), and the rows down its
            // middle with ink on them
            let spot = |img: &Rgb8| {
                let mut colour = 0;
                for y in 298..=342 {
                    for x in 158..=202 {
                        let (dx, dy) = (x as f64 + 0.5 - 180.0, y as f64 + 0.5 - 320.0);
                        colour += usize::from(dx * dx + dy * dy <= 22.0 * 22.0 && img.px(x, y) == col.as_slice());
                    }
                }
                let ink = (305..=335)
                    .filter(|&y| (173..=187).any(|x| img.px(x, y) == INK.as_slice()))
                    .count();
                (colour, ink)
            };
            let (before, _) = spot(&balls_layer(&pic, h.t - 1e-6, view));
            assert!(before > 300, "{}: ball {} before its pop: {before}", name(m), h.ball);
            let after = [h.t + m.clock.bar / 8.0, (h.t + end) / 2.0, end].map(|p| spot(&balls_layer(&pic, p, view)));
            for (colour, ink) in after.into_iter().chain([spot(&pic.draw(end, view).0)]) {
                assert!(
                    colour == 0 && ink >= 27,
                    "{}: ball {} after its pop: {colour} {ink}",
                    name(m),
                    h.ball
                );
            }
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
