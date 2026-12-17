//! The page's tests: the follow cam's rules and the hit stop on real matches (every kit, 1 to 4 a side, 24 to 44 bars,
//! played with their traces), the shot's head, and the picture's frames.

use std::sync::{Arc, LazyLock};

use bf_barfight::kit::{KITS, Kit, kit};
use bf_barfight::page::{BALL_R, PAGE_H, PAGE_W, PieceKind};
use bf_barfight::{Match, Play, Setup, Turn, run};
use bf_core::fightfile::BarSettings;
use bf_core::turns::Clock;

use super::camera::{WHOLE, Z_KO, Z_MAX, Z_MIN, camera_at, landing, lands, to_screen};
use super::*;
use crate::config::{FPS, H, NF, W};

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

/// Each frame of the video at 30 fps: its time, its picture time and the camera then, as the picture has it.
fn frames(m: &Match, keys: &[CamKey]) -> Vec<(f64, f64, (f64, f64, f64))> {
    (0..NF)
        .map(|f| {
            let t = f as f64 / f64::from(FPS);
            (t, picture_time(m, t), camera_at(m, keys, t))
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
        for (t, p, (_, _, z)) in frames(m, &keys) {
            assert!(
                z >= Z_MIN - 1e-12 && z <= most(p) + 1e-12,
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
        // the frames: a still camera starts to move only on a beat
        let cams = frames(m, &keys);
        for f in 1..cams.len() {
            let (_, p0, before) = cams[f - 1];
            let (t1, p1, now) = cams[f];
            let still = f < 2 || cams[f - 2].2 == before;
            if now != before && still {
                let next_beat = (p0 / beat - 1e-9).ceil() * beat;
                assert!(
                    next_beat < p1,
                    "{}: the camera starts to move between {p0} and {p1} (the frame at {t1} s), with no beat between",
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
        let first = cam_at(&keys, picture_time(m, 0.0));
        let last = cam_at(&keys, picture_time(m, 61.0 - 1.0 / 30.0));
        assert_eq!(first, last, "{}", name(m));
        assert_eq!(first, WHOLE, "{}", name(m));
    }
    let pic = picture(0);
    assert!(
        pic.frame(0) == pic.frame(pic.nf() - 1),
        "the first and last frames differ"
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
        // glides; nothing pulses on the beat
        let cams = frames(m, &keys);
        for w in cams.windows(2) {
            let ((_, p0, (_, _, z0)), (t1, p1, (_, _, z1))) = (w[0], w[1]);
            let k = keys.partition_point(|k| k.t <= p0);
            if k == 0 || k == keys.len() || keys.partition_point(|k| k.t <= p1) != k {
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

#[test]
fn the_hit_stop_holds_the_frame() {
    let pic = picture(1);
    let m = pic.record();
    let stop = m.clock.bar / 16.0;
    let fps = f64::from(pic.fps());
    let turn = (m.turns.iter())
        .filter(|turn| lands(turn) && pic.camera(turn.t_one).2 < Z_MAX - 0.12)
        .find(|turn| {
            // two frames at least in the stop
            let first = (turn.t_one * fps).ceil();
            (first + 1.0) / fps < turn.t_one + stop
        })
        .expect("a turn whose stop holds two frames, short of the closest zoom");
    let first = (turn.t_one * fps).ceil() as usize;
    let held: Vec<usize> = (first..)
        .take_while(|&f| (f as f64) / fps < turn.t_one + stop)
        .collect();
    let frame = pic.frame(held[0]);
    for &f in &held[1..] {
        assert!(pic.frame(f) == frame, "frame {f} moves in the stop");
    }
    // the punch shows as the stop ends
    let after = held[held.len() - 1] + 1;
    assert!(pic.frame(after) != frame, "frame {after} is still the stop's");
    assert!(
        pic.camera(after as f64 / fps).2 > pic.camera(held[0] as f64 / fps).2,
        "no punch after the stop"
    );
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
        let z_at = |t: f64| cam_at(&keys, picture_time(m, t)).2;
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
            let view = cam_at(&keys, picture_time(m, t));
            assert!((view.2 - Z_KO).abs() < 1e-9, "{}: zoom {} at {t} s", name(m), view.2);
            // on the shooter: in the middle of the screen, or as near as the page's edge lets it
            let ball = &m.balls[by];
            let (sx, sy) = to_screen(view, ball.x, ball.y);
            let (half_w, half_h) = (W as f64 / 2.0 / Z_KO, H as f64 / 2.0 / Z_KO);
            let edge_x = (view.0 - half_w).abs() < 1e-9 || (view.0 - (PAGE_W - half_w)).abs() < 1e-9;
            let edge_y = (view.1 - half_h).abs() < 1e-9 || (view.1 - (PAGE_H - half_h)).abs() < 1e-9;
            assert!(
                (sx - W as f64 / 2.0).abs() < 1e-6 || edge_x,
                "{}: ball {by} at {sx} across",
                name(m)
            );
            assert!(
                (sy - H as f64 / 2.0).abs() < 1e-6 || edge_y,
                "{}: ball {by} at {sy} down",
                name(m)
            );
            let r = BALL_R * Z_KO;
            let inside = sx >= r && sx <= W as f64 - r && sy >= r && sy <= H as f64 - r;
            assert!(
                inside,
                "{}: ball {by} at ({sx}, {sy}) is not all on the screen",
                name(m)
            );
        }
    }
    assert!(
        checked > 0 && at_aim > 0 && later > 0,
        "K.O.s checked: {checked}, {at_aim} at the aim, {later} later"
    );
}

#[test]
fn aim_shows_shooter_and_ring() {
    let mut aims = 0;
    for m in MATCHES.iter() {
        let keys = cam_plan(m);
        for turn in &m.turns {
            let (Some(shooter), Some(aim)) = (turn.ball, &turn.aim) else {
                continue;
            };
            if turn.play == Play::Over {
                continue;
            }
            aims += 1;
            let me = &m.balls[shooter];
            let on = [[me.x, me.y, BALL_R], [aim.x, aim.y, aim.ring]];
            // the glide from the aim ends on a view with both on the screen, before the shot lands
            let shows = |k: &CamKey| {
                on.iter().all(|&[x, y, r]| {
                    let (sx, sy) = to_screen(k.view(), x, y);
                    let r = r * k.z;
                    sx - r >= -1e-9 && sx + r <= W as f64 + 1e-9 && sy - r >= -1e-9 && sy + r <= H as f64 + 1e-9
                })
            };
            let framed = (keys.iter())
                .filter(|k| k.t > turn.t_aim && k.t < turn.t_one)
                .any(shows);
            assert!(framed, "{}: turn {} never shows its shooter and ring", name(m), turn.n);
        }
    }
    assert!(aims > 0);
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
        assert!(logged == *frame && log.boxes.is_empty(), "frame {f}");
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
