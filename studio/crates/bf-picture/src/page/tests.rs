//! The page's tests: the follow cam's rules and the hit stop on real matches (every kit, 1 to 4 a side, 24 to 44 bars,
//! played with their traces), the shot's head, and the picture's frames.

use std::sync::{Arc, LazyLock};

use std::collections::BTreeSet;

use bf_barfight::kit::{Form, KITS, Kit, kit};
use bf_barfight::page::{BALL_R, PAGE_H, PAGE_W, PieceKind};
use bf_barfight::{Match, Play, Setup, Side, Turn, run};
use bf_core::fightfile::BarSettings;
use bf_core::turns::Clock;

use super::camera::{
    BALL_Y, S, WHOLE, Z_FOLLOW, Z_KO, Z_MAX, Z_MIN, ball_middle, landing, lands, project, to_page, to_screen, to_world,
    world,
};
use super::*;
use crate::camera::{Cam, NEAR};
use crate::config::{FPS, H, NF, SAFE, W};
use crate::scene::R_BALL;
use crate::ui::{Kind, Noted};

/// The tempos the sample is played at: 24, 26, 30, 32, 36, 40 and 44 bars (never 25, which has no K.O. turn).
const TEMPOS: [f64; 7] = [96.0, 104.0, 118.0, 126.0, 140.0, 156.0, 172.0];

/// Matches the sample adds by hand (side A, side B, balls a side, tempo, seed), for what the rest may miss.
const EXTRA: [(&str, &str, u8, f64, u64); 9] = [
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

/// Where the ball standing at the page point (`x`, `y`) is on the screen through the camera `view`, in 3D: its middle,
/// floating over the page, and its radius as Boxing draws a ball (its radius in the world times the focal length over
/// its depth).
fn ball_3d(view: (f64, f64, f64), x: f64, y: f64) -> (f64, f64, f64) {
    let cam = world(view);
    let (sx, sy, depth) = project(&cam, ball_middle(x, y)).expect("in front of the camera");
    (sx, sy, R_BALL * cam.f / depth)
}

/// The screen box round the ball standing at the page point (`x`, `y`) through the camera `view`, in 3D.
fn ball_box(view: (f64, f64, f64), x: f64, y: f64) -> [f64; 4] {
    let (sx, sy, r) = ball_3d(view, x, y);
    [sx - r, sy - r, sx + r, sy + r]
}

/// Where the page point (`x`, `y`), at the balls' height (where the shots fly and land), is on the screen through the
/// camera `view`, in 3D.
fn point_3d(view: (f64, f64, f64), x: f64, y: f64) -> (f64, f64) {
    let (sx, sy, _) = project(&world(view), ball_middle(x, y)).expect("in front of the camera");
    (sx, sy)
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
        opening: None,
        fps,
    }
}

/// The picture of the sample's `k`th match at 30 fps.
fn picture(k: usize) -> BarPicture {
    BarPicture::new(Arc::new(MATCHES[k].clone()), art(30))
}

/// The follow cam in 3D is Boxing's camera on the spike's world (the Bar Fight look plan's global constraints): a page
/// unit is 0.6 / 22 world units, so a ball's 22 are Boxing's ball's 0.6; the page lies on the floor (`y = 0`), its
/// middle on the world's origin, its top far from the camera and side A on the left; the balls float with their
/// middles 0.98 over it. A view (`cx`, `cy`, `z`) is Boxing's camera looking at the page point (`cx`, `cy`), 0.3 over
/// the floor, from 27.5 / `z` away, at yaw 0, pitch 58, a field of view of 36 and its optical centre on row 288.
/// [`project`] is Boxing's own projection of a point (`Cam::wp` and `Cam::depth` of one row), to the bit, and nothing
/// in front of the near plane. At zoom 1 a ball is Boxing's size (22 pixels), at the K.O.'s 1.8 about 40.
#[test]
fn world_is_boxings_camera() {
    assert_eq!(S, 0.6 / 22.0);
    assert_eq!(BALL_Y, 0.98);
    assert_eq!(to_world(PAGE_W / 2.0, PAGE_H / 2.0), [0.0, 0.0, 0.0]);
    assert_eq!(to_world(0.0, 0.0), [-360.0 * S, 0.0, -320.0 * S]);
    assert_eq!(to_world(PAGE_W, PAGE_H), [360.0 * S, 0.0, 320.0 * S]);
    assert_eq!(ball_middle(100.0, 500.0), [-260.0 * S, 0.98, 180.0 * S]);
    let points: Vec<[f64; 3]> = [0.0, 60.0, 333.3, 500.0, PAGE_W]
        .into_iter()
        .flat_map(|x| [0.0, 70.0, 320.0, 570.0, PAGE_H].map(|y| (x, y)))
        .flat_map(|(x, y)| [to_world(x, y), ball_middle(x, y)])
        .collect();
    for view in [
        WHOLE,
        (100.0, 500.0, 1.0),
        (615.2, 177.8, Z_KO),
        (360.0, 320.0, 1.12),
        (0.0, 0.0, 0.7),
    ] {
        let (cx, cy, z) = view;
        let cam = world(view);
        let target = [(cx - 360.0) * S, 0.3, (cy - 320.0) * S];
        let want = Cam::new(target, 27.5 / z, 0.0, 58.0, 36.0, Some(288.0), 0.0, NEAR);
        assert_eq!(cam, want, "{view:?}");
        for &p in &points {
            let (sx, sy) = cam.wp(&[p])[0];
            assert_eq!(project(&cam, p), Some((sx, sy, cam.depth(&[p])[0])), "{view:?}: {p:?}");
        }
        // the point it looks at on the optical centre, 27.5 / z away
        let (sx, sy, depth) = project(&cam, target).expect("the target");
        assert_eq!(sx, 180.0, "{view:?}");
        assert!(
            (sy - 288.0).abs() < 1e-9 && (depth - 27.5 / z).abs() < 1e-9,
            "{view:?}: {sy}, {depth}"
        );
        // nothing behind the camera, nor nearer than its near plane
        let ahead = |d: f64| std::array::from_fn(|i| cam.pos[i] + cam.m[2][i] * d);
        assert_eq!(project(&cam, cam.pos), None, "{view:?}");
        assert_eq!(project(&cam, ahead(-1.0)), None, "{view:?}");
        assert_eq!(project(&cam, ahead(NEAR / 2.0)), None, "{view:?}");
        assert!(project(&cam, ahead(1.0)).is_some(), "{view:?}");
    }
    // straight: side A on the left, the page's top far (higher on the screen, and deeper)
    let cam = world(WHOLE);
    let at = |x: f64, y: f64| project(&cam, to_world(x, y)).expect("on the page");
    assert!(at(100.0, 320.0).0 < 180.0 && at(620.0, 320.0).0 > 180.0);
    let (top, bottom) = (at(360.0, 0.0), at(360.0, PAGE_H));
    assert!(top.1 < bottom.1 && top.2 > bottom.2, "{top:?}, {bottom:?}");
    // a ball at the point the camera looks at: Boxing's size at zoom 1, about 40 pixels at the K.O.'s close-up
    let (_, _, r1) = ball_3d((360.0, 320.0, 1.0), 360.0, 320.0);
    let (_, _, r_ko) = ball_3d((360.0, 320.0, Z_KO), 360.0, 320.0);
    assert!((r1 - 22.0).abs() < 0.1 && (r_ko - 40.0).abs() < 0.5, "{r1}, {r_ko}");
}

/// The whole page (bar 1's view, a lost turn's, the last bar's) shows the whole page in 3D: through the camera at its
/// zoom ([`Z_MIN`]) each of the page's four corners is in the frame, 4 pixels in from its edges at least, and under the
/// top bar's beat dots and over the safe zone's foot; and every ball of the sample stands whole in the safe zone. It is
/// the closest zoom to a hundredth that keeps the corners 4 pixels in: the page's near edge is nearer the camera than
/// its middle, so at 0.5 (the flat page's whole width across the screen) its near corners fall outside the frame.
#[test]
fn whole_page_fits() {
    const IN: f64 = 4.0;
    let corners = |view: (f64, f64, f64)| {
        let cam = world(view);
        [[0.0, 0.0], [PAGE_W, 0.0], [0.0, PAGE_H], [PAGE_W, PAGE_H]]
            .map(|[x, y]| project(&cam, to_world(x, y)).expect("in front of the camera"))
    };
    let in_frame_by = |view: (f64, f64, f64), by: f64| {
        (corners(view).iter()).all(|&(sx, sy, _)| sx >= by && sx <= W as f64 - by && sy >= by && sy <= H as f64 - by)
    };
    assert_eq!(WHOLE, (PAGE_W / 2.0, PAGE_H / 2.0, Z_MIN));
    assert!(in_frame_by(WHOLE, IN), "{:?}", corners(WHOLE));
    for (sx, sy, _) in corners(WHOLE) {
        assert!(
            sy > f64::from(hud::DOTS[3]) && sy < f64::from(SAFE.3),
            "a corner at ({sx}, {sy})"
        );
    }
    let closer = (WHOLE.0, WHOLE.1, Z_MIN + 0.01);
    assert!(!in_frame_by(closer, IN), "{:?}", corners(closer));
    let flat = (WHOLE.0, WHOLE.1, 0.5);
    assert!(!in_frame_by(flat, 0.0), "{:?}", corners(flat));
    let mut balls = 0;
    for m in MATCHES.iter() {
        for (i, b) in m.balls.iter().enumerate() {
            let bx = ball_box(WHOLE, b.x, b.y);
            assert!(in_safe(bx), "{}: ball {i} at {bx:?}", name(m));
            balls += 1;
        }
    }
    assert!(balls > 200);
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
        let (first, _) = pic.draw(picture_time(m, 0.0), pic.camera(0.0));
        let (left, _) = pic.draw(picture_time(m, end), pic.camera(end));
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
/// punch is done as the stop ends. Over the sample, each follow ends at Boxing's own framing, zoom 1 ([`Z_FOLLOW`]),
/// and each punch at its zoom on the one + 0.12, at most 1.4.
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
        pic.screen(&mut held_page, &mut log, t, view);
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
        let (bar, stop) = (m.clock.bar, m.clock.bar / 16.0);
        let z = |t: f64| cam_at(&keys, t).2;
        for turn in turn_shots(m) {
            let one = turn.t_one;
            // the follow, to where the shot lands, or to where its way ends
            let end = landing(m, turn).or_else(|| (turn.traces.first()).and_then(|tr| shot_pos(tr, one, bar, one)));
            if end.is_some() && !wide(turn) {
                assert!(
                    z(one) == Z_FOLLOW,
                    "{}: turn {} follows to {}, not {Z_FOLLOW}",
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

/// After the K.O. the camera pushes in close on the winner (CK3): from the first beat at or after the K.O. (and its
/// punch), to 1.8, the one time it comes past 1.4, on the ball whose hit popped the last ball (for a K.O. at the aim,
/// the ball that left the damage), over the rest of the K.O.'s bar (a beat at least), and holds to the last bar. In
/// 3D, that ball stands in the middle of the camera's frame, whole in it, about 40 pixels across its radius.
#[test]
fn ko_closes_up_at_1_8() {
    assert_eq!(Z_KO, 1.8);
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
        // done within the K.O.'s bar and a beat, and held to the last bar, its ball in the middle of the frame
        let (mx, my) = frame_middle();
        let ball = &m.balls[by];
        for t in [t_ko + bar + bar / 4.0, (t_ko + last_bar) / 2.0, last_bar] {
            let view = cam_at(&keys, t);
            assert!((view.2 - Z_KO).abs() < 1e-9, "{}: zoom {} at {t} s", name(m), view.2);
            let (sx, sy, r) = ball_3d(view, ball.x, ball.y);
            assert!(
                in_frame([sx - r, sy - r, sx + r, sy + r]),
                "{}: ball {by} at ({sx}, {sy}) is not all in the camera's frame",
                name(m)
            );
            assert!(
                (sx - mx).abs() < 1e-6 && (sy - my).abs() < 1e-6,
                "{}: ball {by} at ({sx}, {sy}), not in the middle of the frame",
                name(m)
            );
            assert!(
                r > 38.0 && r < 44.0,
                "{}: ball {by} is {r} pixels across its radius",
                name(m)
            );
        }
    }
    assert!(
        checked > 0 && at_aim > 0 && later > 0,
        "K.O.s checked: {checked}, {at_aim} at the aim, {later} later"
    );
}

/// At each aim the camera pulls back to show the shooter and its target together (CT3), in 3D: at the view the aim's
/// glide ends on, each stands whole in the camera's frame (the safe zone under the top bar and the beat dots, R35,
/// R41), the shooter and the ball it aims at, or for a special that picks its own balls, the balls it hits. The aim is
/// no closer than the follow's end, so from the aim the camera only pushes in to the landing.
#[test]
fn aims_show_shooter_and_target() {
    let mut aims = 0;
    for m in MATCHES.iter() {
        let keys = cam_plan(m);
        for turn in turn_shots(m) {
            let shooter = turn.ball.expect("a shooter");
            // the view the aim's glide ends on, before the shot lands
            let aim = (keys.iter())
                .find(|k| k.t > turn.t_aim && k.t < turn.t_one)
                .expect("the aim's key");
            let mut shown = vec![shooter];
            match &turn.aim {
                Some(target) => shown.push(target.ball),
                None => shown.extend(turn.hits.iter().filter(|h| h.t >= turn.t_one).map(|h| h.ball)),
            }
            for b in shown {
                let ball = &m.balls[b];
                let bx = ball_box(aim.view(), ball.x, ball.y);
                assert!(
                    in_frame(bx),
                    "{}: turn {} aims with ball {b} at {bx:?} through {:?}",
                    name(m),
                    turn.n,
                    aim.view()
                );
            }
            assert!(
                aim.z >= Z_MIN - 1e-12 && aim.z <= Z_FOLLOW + 1e-12,
                "{}: turn {} aims at zoom {}",
                name(m),
                turn.n,
                aim.z
            );
            aims += 1;
        }
    }
    assert!(aims > 500, "{aims} aims");
}

/// On the one the camera punches in on the landing (CI1) to Boxing's own framing or a little closer, a zoom from 1.0
/// to 1.2, with the landing in the camera's frame as the punch starts and when it is done (in 3D, at the balls'
/// height, where the shots fly and land): every turn's first landing. From then on the zoom stays on the hit (CR1;
/// a special's hops along its later hits keep it) to the turn's end, where the next aim starts, but on the K.O.'s
/// turn, which pushes in for its close-up. A wide special (a beam, a wave, a big ring, a fan, every ball) keeps its
/// wide frame instead (CS4): its punch, a little closer round the frame's middle, keeps its landing in the frame, and
/// so does its view on the one where its aim framed it (where the aim is not the whole page).
#[test]
fn landings_push_in() {
    let (mut pushed, mut wide_ones) = (0, 0);
    for m in MATCHES.iter() {
        let keys = cam_plan(m);
        let stop = m.clock.bar / 16.0;
        for turn in turn_shots(m) {
            let Some([x, y]) = landing(m, turn) else {
                continue;
            };
            let framed = |t: f64| {
                let (sx, sy) = point_3d(cam_at(&keys, t), x, y);
                in_frame([sx, sy, sx, sy])
            };
            let (one, done) = (turn.t_one, turn.t_one + stop);
            assert!(framed(done), "{}: turn {} after the punch", name(m), turn.n);
            if wide(turn) {
                wide_ones += 1;
                assert!(
                    framed(one) || cam_at(&keys, one).2 == Z_MIN,
                    "{}: turn {} on the one",
                    name(m),
                    turn.n
                );
                continue;
            }
            pushed += 1;
            assert!(framed(one), "{}: turn {} on the one", name(m), turn.n);
            let z = cam_at(&keys, done).2;
            assert!(
                (1.0..=1.2).contains(&z),
                "{}: turn {} lands at zoom {z}",
                name(m),
                turn.n
            );
            if m.ko_turn != Some(turn.n) {
                for k in 0..=32 {
                    let t = done + (turn.t_end - done) * f64::from(k) / 32.0;
                    assert_eq!(cam_at(&keys, t).2, z, "{}: turn {} at {t} s", name(m), turn.n);
                }
            }
        }
    }
    assert!(
        pushed > 300 && wide_ones > 20,
        "{pushed} landings pushed in on, {wide_ones} wide"
    );
}

/// As the camera follows a shot, the shot's head stays on the screen all the way from the shooter to its landing,
/// and in the safe zone in all but a few follows (R35), in 3D, at the balls' height where it flies. The camera frames
/// the shot's way at its aim and its landing at its end, not each moment between: a head flying up ahead of the
/// camera leaves its frame (the safe zone under the top bar and the beat dots, R41) for a moment in about one follow
/// in ten.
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
                let (sx, sy) = point_3d(cam_at(&keys, t), x, y);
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
/// ball's middle under them, in 3D: wherever a ball stands on the page, the view on it at every zoom (a follow's, a
/// punch's, the K.O.'s close-up) and an aim's view of it, alone or with a ring round another ball, keep its middle
/// below the dots; and on the sample's matches, so does each aim for its shooter and its target, each punch for its
/// landing and the K.O.'s close-up for its shooter.
#[test]
fn framings_clear_the_top_bar() {
    // below the dots' plate, the lowest of the screen's parts up there (the top bar is rows 100 to 145, the dots 149
    // to 164)
    let clear = |view: (f64, f64, f64), [x, y]: [f64; 2]| point_3d(view, x, y).1 >= f64::from(hud::DOTS[3]);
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
    // the desk round the line-up card, which covers the page
    for y in (0..H).filter(|&y| !(92..504).contains(&y)) {
        for x in 0..W {
            assert_eq!(cover.px(x, y), &DESK, "({x}, {y})");
        }
    }
    // under the card: the whole page in the middle of the screen, the desk round it (the flat page's drawing at the
    // whole page's zoom, 0.46: from about 14 to 346 across and 173 to 467 down)
    let view = pic.camera(0.0);
    assert_eq!(view, WHOLE);
    let (frame, _) = pic.draw(picture_time(m, 0.0), view);
    let ((left, top), (right, bottom)) = (to_screen(WHOLE, 0.0, 0.0), to_screen(WHOLE, PAGE_W, PAGE_H));
    // whether the pixel's middle is on the page, grown by `by` pixels on every side
    let on_page = |x: usize, y: usize, by: f64| {
        let (x, y) = (x as f64 + 0.5, y as f64 + 0.5);
        x > left - by && x < right + by && y > top - by && y < bottom + by
    };
    let (mut sum, mut n) = ([0.0; 3], 0.0);
    for y in 0..H {
        for x in 0..W {
            if !on_page(x, y, 2.0) {
                assert_eq!(frame.px(x, y), &DESK, "({x}, {y})");
            } else if on_page(x, y, -2.0) {
                for (s, &v) in sum.iter_mut().zip(frame.px(x, y)) {
                    *s += f64::from(v);
                }
                n += 1.0;
            }
        }
    }
    assert!(n > 300.0 * 280.0, "{n} pixels of the page");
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

/// The marks sit over the bitten page as they sit over paper: where a burn's middle (well inside both its scorch
/// blots) lies on a printed note a bite took away, the page at the video's end is the bitten page there under the
/// burn's two layers of scorch; where a crack runs over one, its ink stays (each pixel there is the crack's ink or the
/// bitten page, and some are ink). Only pixels well inside a hole, where the note's ink was all round them before the
/// bite and off the staves' lines, away from the balls, from every other mark and from cover written there. Cover a
/// later turn wrote over a mark hides it: where that cover is whole at the end, it is ink.
#[test]
fn marks_sit_over_bitten_notes() {
    // `px::Surface::mix` on a byte frame: the mix, cut to a byte
    let mix = |c: [u8; 3], col: crate::camera::V3, a: f64| -> [u8; 3] {
        std::array::from_fn(|k| (f64::from(c[k]) * (1.0 - a) + col[k] * a).clamp(0.0, 255.0) as u8)
    };
    let (mut burns, mut cracks, mut hidden) = (0, 0, 0);
    for (n, m) in MATCHES.iter().enumerate() {
        let pic = picture(n);
        let end = picture_time(m, (pic.nf() - 1) as f64 / f64::from(FPS));
        let marks: Vec<(&Turn, &bf_barfight::Mark)> = (m.turns.iter())
            .flat_map(|turn| turn.marks.iter().map(move |mk| (turn, mk)))
            .collect();
        let written: Vec<&bf_barfight::Write> = m.turns.iter().flat_map(|turn| &turn.writes).collect();
        for (i, &(turn, mk)) in marks.iter().enumerate() {
            let form = shots::form_of(turn);
            let burn = matches!(
                form,
                Some(
                    Form::TwoShots
                        | Form::ThreeShots
                        | Form::ManyShots
                        | Form::Beam
                        | Form::Wave
                        | Form::EveryBall
                        | Form::Fan
                )
            );
            let crack = matches!(form, Some(Form::Crash | Form::Giant));
            if !(burn || crack) {
                continue;
            }
            // the mark's middle at the screen's middle, a page unit a pixel
            let view = (mk.x, mk.y, 1.0);
            // a burn's middle, inside both blots; a crack's lines, out to nearly its edge
            let reach = if burn { 0.35 * mk.r } else { 0.95 * mk.r };
            let printed = pic.paper.view(view);
            let layer = page_layer(&pic, &printed, end, view);
            let frame = pic.draw(end, view).0;
            let far = |x: f64, y: f64, ax: f64, ay: f64, r: f64| (ax - x) * (ax - x) + (ay - y) * (ay - y) > r * r;
            // cover a later turn wrote over the mark hides it: ink there, unless bitten since
            let k = m
                .turns
                .iter()
                .position(|t| std::ptr::eq(t, turn))
                .expect("the mark's turn");
            let later: Vec<&bf_barfight::Write> = m.turns[k + 1..].iter().flat_map(|t| &t.writes).collect();
            for sy in (320.0 - reach).floor() as usize..=(320.0 + reach).ceil() as usize {
                for sx in (180.0 - reach).floor() as usize..=(180.0 + reach).ceil() as usize {
                    let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
                    if far(x, y, mk.x, mk.y, reach) || !later.iter().any(|w| w.piece.contains(x, y)) {
                        continue;
                    }
                    if layer.px(sx, sy) == INK.as_slice() {
                        hidden += 1;
                        assert_eq!(
                            frame.px(sx, sy),
                            INK.as_slice(),
                            "{}: turn {}'s mark at ({x:.1}, {y:.1}) under later cover",
                            name(m),
                            turn.n
                        );
                    }
                }
            }
            for h in pic.scene.page.holes() {
                let before = page_layer(&pic, &printed, h.t - 1e-6, view);
                for sy in (320.0 - reach).floor() as usize..=(320.0 + reach).ceil() as usize {
                    for sx in (180.0 - reach).floor() as usize..=(180.0 + reach).ceil() as usize {
                        let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
                        let inked =
                            (sy - 1..=sy + 1).all(|j| (sx - 1..=sx + 1).all(|i| before.px(i, j) == INK.as_slice()));
                        let alone = (marks.iter().enumerate())
                            .all(|(j, &(_, o))| j == i || far(x, y, o.x, o.y, 1.25 * o.r + 4.0));
                        if far(x, y, mk.x, mk.y, reach)
                            || far(x, y, h.x, h.y, 0.6 * h.r)
                            || !inked
                            || paper::near_a_line(x, y, 2.5)
                            || !alone
                            || m.balls.iter().any(|b| !far(x, y, b.x, b.y, 1.6 * BALL_R + 2.0))
                            || written.iter().any(|w| w.piece.contains(x, y))
                        {
                            continue;
                        }
                        let under = layer.px(sx, sy);
                        let under = [under[0], under[1], under[2]];
                        let got = frame.px(sx, sy);
                        if burn {
                            burns += 1;
                            let want = mix(mix(under, specials::SCORCH, 0.3), specials::SCORCH, 0.3);
                            assert_eq!(
                                got,
                                want.as_slice(),
                                "{}: turn {}'s burn at ({x:.1}, {y:.1}) over the bitten page's {under:?}",
                                name(m),
                                turn.n
                            );
                        } else {
                            cracks += usize::from(got == INK.as_slice());
                            assert!(
                                got == INK.as_slice() || got == under.as_slice(),
                                "{}: turn {}'s crack at ({x:.1}, {y:.1}): {got:?} over the bitten page's {under:?}",
                                name(m),
                                turn.n
                            );
                        }
                    }
                }
            }
        }
    }
    assert!(
        burns > 100 && cracks > 0 && hidden > 0,
        "{burns} burnt pixels, {cracks} inked by a crack, {hidden} hidden under later cover"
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

// The screen over the page (design 6.2).

/// The art with a request: the requester's comment pinned on the line-up card, side A's name their pick, and the end
/// ask on the winner card.
fn request_art(fps: u32) -> BarArt {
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
    BarPicture::new(Arc::new(MATCHES[k].clone()), art)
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

/// Every word and plate the screen draws stays inside the phone's safe area (design 6.2): the boxes logged every 0.25 s
/// of real matches (1 to 4 a side, K.O.s early and late, matches without one), with and without a request, at 30 and
/// 60 fps. Nothing is filed as a caption, which the safe-zone check reports where it overlaps a panel.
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
    let mut seen = BTreeSet::new();
    for (k, request, fps) in cases {
        let pic = picture_with(k, if request { request_art(fps) } else { art(fps) });
        for q in 0..=244 {
            let t = f64::from(q) * 0.25;
            let f = bf_core::py::round_half_even(t * f64::from(fps)) as usize;
            let (_, log) = pic.frame_logged(f);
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
        "mini-map",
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
            // the ball on its side of the numbers, clear of them, in its side's colour
            let r = f64::from(row.r);
            assert!(
                (side == Side::A && x + r < f64::from(number.x0)) || (side == Side::B && x - r > f64::from(number.x1))
            );
            assert_eq!(
                cover.px(x as usize, y as usize),
                &pic.art().colors[side.index()],
                "{}: row {j}",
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
        // halfway through the flight, each ball halfway from its card spot to its spot on the page
        let (bar, fps) = (m.clock.bar, f64::from(pic.fps()));
        let t = ((bar - bar / 8.0) * fps).round() / fps;
        let u = crate::config::ease((t - (bar - bar / 4.0)) / (bar / 4.0));
        assert!(u > 0.2 && u < 0.8);
        let (img, _) = pic.at(t);
        let flying: Vec<((f64, f64), f64, usize)> = (rows.iter())
            .map(|row| {
                let b = &m.balls[row.ball];
                let (px, py) = to_screen(pic.camera(t), b.x, b.y);
                let at = (row.at.0 + (px - row.at.0) * u, row.at.1 + (py - row.at.1) * u);
                let r = f64::from(row.r) + (BALL_R * pic.camera(t).2 - f64::from(row.r)) * u;
                (at, r, b.side.index())
            })
            .collect();
        for (j, &((x, y), r, s)) in flying.iter().enumerate() {
            let alone = (flying.iter().enumerate()).all(|(i, &((x2, y2), r2, _))| {
                let (dx, dy) = (x - x2, y - y2);
                i == j || (dx * dx + dy * dy).sqrt() > r + r2 + 2.0
            });
            if alone {
                let p = img.px(x.round() as usize, y.round() as usize);
                assert_eq!(p, &pic.art().colors[s], "{}: ball {j} is not halfway at {t}", name(m));
            }
        }
    }
}

/// The line-up card plays with the music (design 7, OP1): each ball's number turns red and its ball swells from the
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
            for (j, row) in lu.rows.iter().enumerate() {
                assert_eq!(row.note, times.notes[j], "{}: row {j}", name(m));
                let col = pic.art().colors[m.balls[row.ball].side.index()];
                // the number red, the ball past its radius
                let lit = |t: f64| {
                    let (img, log) = pic.at(t);
                    let number = labelled(&log, &row.number).unwrap();
                    let edge = (row.at.0.round() + f64::from(row.r) + 1.0) as usize;
                    (reds(&img, number) > 0, img.px(edge, row.at.1.round() as usize) == col)
                };
                let at = times.notes[j];
                if at > 0.0 {
                    assert_eq!(lit(at - 1e-6), (false, false), "{}: row {j} before its note", name(m));
                    assert_eq!(lit(at), (true, true), "{}: row {j} on its note at {at}", name(m));
                } else {
                    assert_eq!(lit(0.0), (false, false), "{}: the cover", name(m));
                    assert_eq!(lit(1e-3), (true, true), "{}: row {j} on its note", name(m));
                }
                assert_eq!(lit(at + bar / 8.0), (false, false), "{}: row {j} an eighth on", name(m));
                // a swung note waits for the music
                if at > straight.notes[j] {
                    assert_eq!(lit(straight.notes[j]), (false, false), "{}: row {j} too soon", name(m));
                }
            }
            let vs = |t: f64| {
                let (img, log) = pic.at(t);
                let b = labelled(&log, "VS").unwrap();
                (reds(&img, b) > 0, b.y1 - b.y0)
            };
            let (plain, big) = (7 * 5, 7 * 6);
            assert_eq!(vs(times.vs - 1e-6), (false, plain), "{}: VS before its note", name(m));
            assert_eq!(vs(times.vs), (true, big), "{}: VS on its note", name(m));
            if times.vs > straight.vs {
                assert_eq!(vs(straight.vs), (false, plain), "{}: VS too soon", name(m));
            }
        }
    }
}

/// The K.O. (design 6.2, KO1): the finishing blow's number slams in big and gold with an ink edge, and the losing
/// side's bars break and are gone.
#[test]
fn ko_number_is_gold() {
    let mut seen = 0;
    for (k, m) in MATCHES.iter().enumerate() {
        let Some((_, t_ko, turn)) = ko_shooter(m) else {
            continue;
        };
        let blow = (turn.hits.iter().rev()).find(|h| h.popped && h.t == t_ko).unwrap();
        let pic = picture(k);
        let fps = f64::from(pic.fps());
        // a few frames on, the slam done
        let f = (t_ko * fps).ceil() as usize + 4;
        let (img, log) = pic.frame_logged(f);
        let want = format!("K.O. -{}", crate::bold::hits::shown(blow.damage, 1.0));
        let b = labelled(&log, &want).unwrap_or_else(|| panic!("{}: no {want} at frame {f}", name(m)));
        assert!(inside(b) && b.y1 - b.y0 >= 6 * 7, "{}: {b:?}", name(m));
        let gold = count(&img, [b.x0, b.y0, b.x1, b.y1], [255, 214, 96]);
        let ink = count(&img, [b.x0, b.y0, b.x1, b.y1], INK);
        assert!(gold > 300 && ink > 150, "{}: {gold} gold and {ink} ink pixels", name(m));
        // the loser's bars: there before the blow, gone once broken
        let loser = m.winner.unwrap().other().index();
        let row = |img: &Rgb8| {
            let (x0, x1) = if loser == 0 { (20, 176) } else { (184, 340) };
            (115..129)
                .flat_map(|y| (x0 + 60..x1 - 60).map(move |x| (x, y)))
                .filter(|&(x, y)| img.px(x, y) != [252, 249, 241])
                .count()
        };
        let before = pic.frame(((t_ko - 0.2) * fps).floor() as usize);
        assert!(row(&before) > 0, "{}: no bars before the K.O.", name(m));
        let t = ((t_ko + 0.6) * fps).ceil() / fps + 1.0 / fps;
        if pic.screen.times.match_screen(t) == 1.0 {
            assert_eq!(row(&pic.at(t).0), 0, "{}: the loser's bars stand at {t}", name(m));
        }
        seen += 1;
    }
    assert!(seen >= 10, "{seen} K.O.s");
}

/// The winner card over the victory bars (design 6.2, WN2): the winning side's name and WINS!, every ball of the side
/// in its order with the damage it did to the other side under it, its colour on each ball still standing, a gold star
/// over the top scorer; with a request, CALLED IT or NOT TODAY to the requester and the end ask.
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
        let card = (log.boxes.iter())
            .find(|b| b.kind == Kind::Panel && b.info == "winner card")
            .unwrap_or_else(|| panic!("{}: no winner card at {t}", name(m)));
        assert!(inside(card), "{}: {card:?}", name(m));
        let words: Vec<&Noted> = (log.boxes.iter())
            .filter(|b| {
                b.kind == Kind::Label && b.x0 >= card.x0 && b.x1 <= card.x1 && b.y0 >= card.y0 && b.y1 <= card.y1
            })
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
        for (j, (&ball, b)) in team.iter().zip(&damages).enumerate() {
            // the ball over its damage, the star over the ball
            let (cx, cy) = ((b.x0 + b.x1) / 2, b.y0 - 6 - 18);
            if full && pic.scene.lives.popped(ball).is_none() {
                assert_eq!(
                    img.px(cx as usize, cy as usize),
                    &pic.art().colors[side.index()],
                    "{}: ball {j}",
                    name(m)
                );
            }
            if full {
                let stars = count(&img, [cx - 10, cy - 18 - 20, cx + 11, cy - 18], [255, 214, 96]);
                assert_eq!(
                    stars > 0,
                    j == top,
                    "{}: ball {j} of {}, top {top}",
                    name(m),
                    team.len()
                );
            }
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
            let (_, log) = pic.at(t);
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

/// The top bar reads the record (design 6.2, TB2): after each turn each side's total is its balls' HP as the record has
/// it (0 once its last ball has popped); the shooter's bar is edged red through its turn, the other side's not; and a
/// side fires only a special whose pill is lit, which goes out as it fires.
#[test]
fn top_bar_reads_the_record() {
    let (mut totals, mut edges, mut fired) = (0, 0, 0);
    for k in [0, 3, 13, 20, 49] {
        let pic = picture(k);
        let m = pic.record();
        let screen = |t: f64| pic.screen.times.match_screen(t) == 1.0;
        // the side's plate: its words, and how many of its pixels are `col` in the rows `y0..y1`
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
                let (_, log) = pic.at(t);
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
                let (img, _) = pic.at(t);
                let red = |s: usize| {
                    let (x0, x1) = if s == 0 { (20, 176) } else { (184, 340) };
                    count(&img, [x0, 100, x1, 146], [255, 59, 48])
                };
                assert!(red(s) > 20 && red(1 - s) == 0, "{}: turn {}'s shooter", name(m), turn.n);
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
                let col = pic.art().colors[s];
                let lit = |t: f64| {
                    let (img, log) = pic.at(t);
                    let b = plate(&log, s).into_iter().find(|b| b.info == word).unwrap();
                    count(&img, [b.x0 - 3, b.y0 - 2, b.x1 + 3, b.y1 + 2], col) > 40
                };
                assert!(
                    lit(turn.t_aim - 1e-3),
                    "{}: turn {} fires {word} unlit",
                    name(m),
                    turn.n
                );
                assert!(
                    !lit(turn.t_aim + 1e-3),
                    "{}: turn {}'s {word} stays lit",
                    name(m),
                    turn.n
                );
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
            let (img, log) = pic.at(t);
            let want = format!("-{}", crate::bold::hits::shown(h.damage, 1.0));
            // the newest of that value (the numbers are drawn in time order)
            let b = (log.boxes.iter().rev())
                .find(|b| b.kind == Kind::Label && b.info == want)
                .unwrap_or_else(|| panic!("{}: no {want} at {t}", name(m)));
            assert!(inside(b), "{}: {b:?}", name(m));
            // alone on its ball for a while, its colours whole
            let alone = (hits.iter()).all(|o| std::ptr::eq(*o, *h) || o.ball != h.ball || (o.t - h.t).abs() > 0.8);
            if alone {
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

/// The mini-map shows the camera's view as a whole red box (R46): wherever the camera looks, at every zoom (from the
/// whole page, which the box takes in whole, to the K.O.'s close-up), all four of its edges show inside the map's ink
/// frame, which stays whole round it. The box's edges are where the view's are on the map (the page's corner at
/// (22, 414), two fifteenths of a pixel a page unit), or a pixel inside the frame where the view runs past the map.
#[test]
fn the_map_boxes_the_view() {
    let pic = picture(0);
    let [x0, y0, x1, y1] = minimap::MAP;
    let mut views = vec![WHOLE];
    for z in [Z_MIN, 0.6, 0.8, 1.0, 1.2, Z_MAX, Z_KO] {
        for cx in [0.0, 120.0, PAGE_W / 2.0, 600.0, PAGE_W] {
            for cy in [0.0, 160.0, PAGE_H / 2.0, 480.0, PAGE_H] {
                views.push((cx, cy, z));
            }
        }
    }
    let m = pic.record();
    views.extend(cam_plan(m).iter().map(|k| k.view()));
    let red = |p: &[u8]| p[0] > 200 && p[1] < 100 && p[2] < 100;
    for view in views {
        // the map alone, at the start, before any ball stands on the page
        let mut img = Rgb8::new(W, H, 3);
        pic.screen.map.draw(&mut img, &mut DrawLog::new(), &pic, 0.0, view, 1.0);
        let on_map = |sx: f64, sy: f64| {
            let (x, y) = to_page(view, sx, sy);
            (22.0 + x * 2.0 / 15.0, 414.0 + y * 2.0 / 15.0)
        };
        let ((l, t), (r, b)) = (on_map(0.0, 0.0), on_map(W as f64, H as f64));
        // its first and last columns and rows, inside the frame
        let inside = |v: f64, lo: i32, hi: i32| v.clamp(f64::from(lo + 1), f64::from(hi - 2));
        let want = [
            inside(l, x0, x1),
            inside(t, y0, y1),
            inside(r - 1.0, x0, x1),
            inside(b - 1.0, y0, y1),
        ];
        // the box: the red pixels inside the frame, round its edges; each edge red all along
        let reds: Vec<(i32, i32)> = ((y0 + 1)..(y1 - 1))
            .flat_map(|y| ((x0 + 1)..(x1 - 1)).map(move |x| (x, y)))
            .filter(|&(x, y)| red(img.px(x as usize, y as usize)))
            .collect();
        assert!(!reds.is_empty(), "no box for the view {view:?}");
        let got = [
            reds.iter().map(|p| p.0).min().unwrap(),
            reds.iter().map(|p| p.1).min().unwrap(),
            reds.iter().map(|p| p.0).max().unwrap(),
            reds.iter().map(|p| p.1).max().unwrap(),
        ];
        for (g, w) in got.iter().zip(want) {
            assert!(
                (f64::from(*g) - w).abs() <= 1.0,
                "the view {view:?}: the box {got:?}, not {want:?}"
            );
        }
        let [bx0, by0, bx1, by1] = got;
        let edges = [
            (bx0..=bx1).map(|x| (x, by0)).collect::<Vec<_>>(),
            (bx0..=bx1).map(|x| (x, by1)).collect(),
            (by0..=by1).map(|y| (bx0, y)).collect(),
            (by0..=by1).map(|y| (bx1, y)).collect(),
        ];
        for (k, edge) in edges.iter().enumerate() {
            assert!(
                edge.iter().all(|&(x, y)| red(img.px(x as usize, y as usize))),
                "the view {view:?}: the box {got:?} has a gap in its edge {k}"
            );
        }
        // the frame round it, ink all round
        let frame = (x0..x1)
            .flat_map(|x| [(x, y0), (x, y1 - 1)])
            .chain((y0..y1).flat_map(|y| [(x0, y), (x1 - 1, y)]));
        for (x, y) in frame {
            assert_eq!(
                img.px(x as usize, y as usize),
                &INK,
                "the view {view:?}: the frame at ({x}, {y})"
            );
        }
    }
}

/// The mini-map fades with the zoom (R48): none of it shows where the view shows the whole page or nearly all of it
/// (zoom 0.6 and less: five sixths of the page's width or more on the flat page), all of it from 0.65 (where the flat
/// page's follow cam ended a shot followed from the whole page; it now follows to 1.0), eased between. Over the video
/// it follows the camera's glides: where the camera holds after a glide, the map shows as much as that zoom lets it, or
/// none where it gives way to a ball the camera frames under it (R53, `the_map_clears_what_the_camera_frames`); through
/// a glide it eases there with the camera, so it changes only while the camera moves and never faster than an eased
/// fade over an eighth note; and the punch on a hit (a sixteenth) does not move it, so it never comes or goes in that
/// blink: through the punch and the hold after it, it shows what it showed as the punch started. Over the sample at 30
/// fps, with holds on the whole page (no map), on K.O. close-ups (the whole map), after punches, and where the map
/// gives way.
#[test]
fn the_map_fades_with_the_zoom() {
    for z in [Z_MIN, 0.55, 0.6] {
        assert_eq!(minimap::by_zoom(z), 0.0, "zoom {z}");
    }
    for z in [0.65, 0.77, 1.0, Z_MAX, Z_KO] {
        assert_eq!(minimap::by_zoom(z), 1.0, "zoom {z}");
    }
    let mut before = 0.0;
    for k in 1..=500 {
        let z = 0.6 + 0.05 * f64::from(k) / 500.0;
        let now = minimap::by_zoom(z);
        assert!(now >= before && now - before < 0.01, "zoom {z}: from {before} to {now}");
        before = now;
    }
    let (mut whole_page, mut close_ups, mut after_punches, mut given_way) = (0, 0, 0, 0);
    for m in MATCHES.iter() {
        let (keys, framing) = camera::framed_plan(m);
        let fade = minimap::Fade::new(m, &keys, &framing);
        let eighth = m.clock.bar / 8.0;
        // the most an eased fade over an eighth note moves from one frame to the next (the quintic's slope is 1.875 at
        // its steepest)
        let most = 1.875 / (eighth * f64::from(FPS)) + 1e-12;
        // the punch: the glide from a landing turn's one over a sixteenth
        let punch = |a: &CamKey, b: &CamKey| {
            (b.t - a.t - m.clock.bar / 16.0).abs() < 1e-9 && m.turns.iter().any(|turn| lands(turn) && turn.t_one == a.t)
        };
        // the camera's last glide by `t`, as its two keys
        let last_glide = |t: f64| {
            (1..keys.len())
                .rev()
                .map(|i| (keys[i - 1], keys[i]))
                .find(|(a, b)| b.t <= t && a.view() != b.view())
        };
        for w in frames(m, &keys).windows(2) {
            let ((t0, _, v0), (t1, _, v1)) = (w[0], w[1]);
            let (s0, s1) = (fade.at(t0), fade.at(t1));
            assert!(
                (s1 - s0).abs() <= most,
                "{}: the map goes from {s0} to {s1} at {t1} s",
                name(m)
            );
            if v0 != v1 {
                continue;
            }
            // the camera holds
            let z = v1.2;
            assert_eq!(s0, s1, "{}: the map changes at {t1} s, the camera holding", name(m));
            assert!(
                s1 <= minimap::by_zoom(z),
                "{}: {s1} of the map at zoom {z}, {t1} s",
                name(m)
            );
            match last_glide(t1) {
                Some((a, b)) if punch(&a, &b) => {
                    assert_eq!(s1, fade.at(a.t), "{}: the punch at {} s moves the map", name(m), a.t);
                    after_punches += 1;
                }
                _ => assert!(
                    s1 == minimap::by_zoom(z) || s1 == 0.0,
                    "{}: the camera holds at zoom {z}, {t1} s, with {s1} of the map showing",
                    name(m)
                ),
            }
            whole_page += usize::from(v1 == WHOLE);
            close_ups += usize::from(z == Z_KO);
            given_way += usize::from(s1 == 0.0 && minimap::by_zoom(z) > 0.0);
        }
    }
    assert!(
        whole_page > 1000 && close_ups > 100 && after_punches > 1000 && given_way > 300,
        "holds: {whole_page} on the whole page, {close_ups} on close-ups, {after_punches} after punches, {given_way} \
         where the map gives way"
    );
}

/// No ball the camera frames sits under the mini-map while more than a quarter of it shows (R48, R53), over the sample:
/// not the shooter nor its target as each aim frames them (the view the aim's glide ends on, held until the camera
/// follows the shot); not a ball the shot hits, nor the foot of the damage number that jumps off it, at the camera's
/// key as the hit lands and at the key the camera settles on after it (for the hit on the one, the follow's end and the
/// punch's; for a later one, the hold on the hit, or the hop a special makes to it), nor where a wide special's pull
/// back to fit what it hit ends, if the ball still stands as it starts; nor the ball the K.O.'s close-up holds. The
/// sample puts the aims' balls in the map's corner often, mostly at the whole page's zoom; the hits less often, as the
/// follow cam centres the hit it zooms in on (mostly a wide special's, near the whole page's zoom).
/// On the screen, a shooter aiming from the map's corner of a whole-page view shows as the page draws it, with no map
/// over it (as the T17 sample's third trumpet in its turns 6 and 10), and so does the ball hit deepest in the map's
/// corner while the camera is zoomed in far enough for R48 to show some of the map (SOPRANO SAX v ENGLISH HORN's
/// ball 2 in its turn 9, at zoom 0.63).
#[test]
fn the_map_clears_what_the_camera_frames() {
    let [x0, y0, x1, y1] = minimap::MAP;
    // whether the foot of the damage number off the ball at the page point `p` stands on the map through `view`
    let foot_on = |view: (f64, f64, f64), [x, y]: [f64; 2]| {
        let (fx, fy) = hud::number_foot(view, x, y);
        (f64::from(x0)..f64::from(x1)).contains(&fx) && (f64::from(y0)..f64::from(y1)).contains(&fy)
    };
    // how much of the ball whose middle is the page point `p` lies under the map through the camera `view`, as a
    // share of its pixels (their middles within its radius)
    let under = |view: (f64, f64, f64), [x, y]: [f64; 2]| {
        let (sx, sy) = to_screen(view, x, y);
        let r = BALL_R * view.2;
        let (mut all, mut covered) = (0u32, 0u32);
        for py in (sy - r).floor() as i32..=(sy + r).ceil() as i32 {
            for px in (sx - r).floor() as i32..=(sx + r).ceil() as i32 {
                let (dx, dy) = (f64::from(px) + 0.5 - sx, f64::from(py) + 0.5 - sy);
                if dx * dx + dy * dy <= r * r {
                    all += 1;
                    covered += u32::from((x0..x1).contains(&px) && (y0..y1).contains(&py));
                }
            }
        }
        f64::from(covered) / f64::from(all.max(1))
    };
    let (mut framed, mut cornered, mut close_ups) = (0, 0, 0);
    let (mut hits, mut hits_cornered, mut feet, mut given_way) = (0, 0, 0, 0);
    let (mut pull_backs, mut pulls_cornered) = (0, 0);
    // the whole-page aim whose shooter lies deepest under the map: (its share there, the match, the aim's key time,
    // the shooter)
    let mut deepest: Option<(f64, usize, f64, usize)> = None;
    // the hit whose ball lies deepest under the map where the camera settles on it zoomed in (to where R48 alone shows
    // some of the map): (its share there, the match, the time the camera settles, the ball)
    let mut deepest_hit: Option<(f64, usize, f64, usize)> = None;
    for (k, m) in MATCHES.iter().enumerate() {
        let (keys, framing) = camera::framed_plan(m);
        let fade = minimap::Fade::new(m, &keys, &framing);
        let times = cards::Times::new(m);
        let shows = |t: f64| times.match_screen(t) * fade.at(t);
        let at = |b: usize| [m.balls[b].x, m.balls[b].y];
        // what the camera frames, read from the record: (its key, the ball)
        let mut on: Vec<(usize, usize)> = Vec::new();
        for turn in turn_shots(m) {
            let a = (keys.iter())
                .position(|k| k.t > turn.t_aim && k.t < turn.t_one)
                .expect("the aim's key");
            let aim = keys[a];
            let shooter = turn.ball.expect("a shooter");
            // the shooter and the ball aimed at, or the balls a special picks; for a wide special all it hits
            let hit: Vec<usize> = turn.hits.iter().filter(|h| h.t >= turn.t_one).map(|h| h.ball).collect();
            let mut aimed: Vec<usize> = vec![shooter];
            match &turn.aim {
                Some(target) => aimed.push(target.ball),
                None => aimed.extend(&hit),
            }
            if turn.aim.is_some() && wide(turn) {
                aimed.extend(&hit);
            }
            for &b in &aimed {
                on.push((a, b));
                framed += 1;
                if under(aim.view(), at(b)) > 0.0 {
                    cornered += 1;
                    assert!(
                        shows(aim.t) <= 0.25,
                        "{}: turn {} aims with ball {b} at {:?} under the map, {} of it showing",
                        name(m),
                        turn.n,
                        at(b),
                        shows(aim.t)
                    );
                }
            }
            let depth = under(aim.view(), at(shooter));
            if aim.z == Z_MIN && deepest.is_none_or(|(d, ..)| depth > d) {
                deepest = Some((depth, k, aim.t, shooter));
            }
            // each ball the shot hits, and the foot of its number: from the camera's key as the hit lands (the key at
            // or before it) through the glides it is in then, to the key it settles on
            for h in turn.hits.iter().filter(|h| h.t >= turn.t_one) {
                let b = at(h.ball);
                let landed = keys.partition_point(|key| key.t <= h.t) - 1;
                let mut settled = landed;
                while settled + 1 < keys.len() && keys[settled + 1].view() != keys[settled].view() {
                    settled += 1;
                }
                on.extend((landed..=settled).map(|key| (key, h.ball)));
                hits += 1;
                let mut seen = false;
                for key in [keys[landed], keys[settled]] {
                    let (ball, foot) = (under(key.view(), b), foot_on(key.view(), b));
                    if ball > 0.0 || foot {
                        seen = true;
                        feet += usize::from(foot);
                        assert!(
                            shows(key.t) <= 0.25,
                            "{}: turn {}'s hit on ball {} at {} s is under the map at the key of {} s (zoom {}), {} \
                             of the map showing",
                            name(m),
                            turn.n,
                            h.ball,
                            h.t,
                            key.t,
                            key.z,
                            shows(key.t)
                        );
                    }
                }
                hits_cornered += usize::from(seen);
                let (key, depth) = (keys[settled], under(keys[settled].view(), b));
                if minimap::by_zoom(key.z) > 0.0 && deepest_hit.is_none_or(|(d, ..)| depth > d) {
                    deepest_hit = Some((depth, k, key.t.max(h.t), h.ball));
                }
            }
            // a wide special's pull back over the second beat after the one, which fits what it hit: each ball it hit
            // that still stands as the pull back starts, and the foot of its number, where the pull back ends
            let beat = m.clock.bar / 4.0;
            let (from, to) = (turn.t_one + beat, turn.t_one + 2.0 * beat);
            if wide(turn)
                && let Some(p) = (keys.iter()).position(|key| (key.t - to).abs() < 1e-9 && key.z != Z_KO)
                && (keys[p - 1].t - from).abs() < 1e-9
            {
                pull_backs += 1;
                let popped = |b: usize| (turn.hits.iter()).any(|h| h.ball == b && h.popped && h.t <= from);
                let standing: BTreeSet<usize> = (turn.hits.iter())
                    .filter(|h| h.t >= turn.t_one && !popped(h.ball))
                    .map(|h| h.ball)
                    .collect();
                let key = keys[p];
                for &b in &standing {
                    on.push((p, b));
                    if under(key.view(), at(b)) > 0.0 || foot_on(key.view(), at(b)) {
                        pulls_cornered += 1;
                        assert!(
                            shows(key.t) <= 0.25,
                            "{}: turn {}'s pull back ends at {} s (zoom {}) with ball {b}, which it hit, under the map, \
                             {} of the map showing",
                            name(m),
                            turn.n,
                            key.t,
                            key.z,
                            shows(key.t)
                        );
                    }
                }
            }
        }
        // the close-up, from where its push ends until the match's screen goes for the winner card
        if let Some((by, _, _)) = ko_shooter(m)
            && let Some(c) = keys.iter().position(|k| k.z == Z_KO)
        {
            on.push((c, by));
            close_ups += 1;
            let close = keys[c];
            assert!(
                under(close.view(), at(by)) == 0.0 || shows(close.t) <= 0.25,
                "{}: the K.O.'s close-up holds ball {by} under the map",
                name(m)
            );
        }
        // and the map gives way to nothing else (R53): where it shows none of itself from a glide's end through the
        // holds and the punch after it, though the zoom would let it show, something the camera frames there is under
        // it
        let mut i = 0;
        while i < keys.len() {
            let mut j = i + 1;
            while j < keys.len()
                && (keys[j - 1].view() == keys[j].view() || keys[j].t - keys[j - 1].t <= m.clock.bar / 16.0 + 1e-9)
            {
                j += 1;
            }
            if fade.at(keys[i].t) == 0.0 && minimap::by_zoom(keys[i].z) > 0.0 {
                given_way += 1;
                assert!(
                    (on.iter())
                        .any(|&(key, b)| (i..j).contains(&key) && minimap::hides(keys[key].view(), at(b)[0], at(b)[1])),
                    "{}: the map gives way from {} s with nothing the camera frames under it",
                    name(m),
                    keys[i].t
                );
            }
            i = j;
        }
    }
    assert!(
        framed > 1000
            && cornered > 50
            && close_ups >= 10
            && hits > 1000
            && hits_cornered > 20
            && pull_backs > 50
            && pulls_cornered >= 1
            && given_way >= 3,
        "{framed} balls framed at aims, {cornered} of them under the map's corner; {hits} hits, {hits_cornered} of \
         them under it ({feet} with their number's foot on it); {pull_backs} pull backs, {pulls_cornered} balls under \
         it where they end; {close_ups} close-ups; the map gives way {given_way} times"
    );
    // on the screen, drawn with nothing over it but the numbers: the shooter deepest in the map's corner of a
    // whole-page aim, and the ball hit deepest in it with the camera zoomed in
    let shows_whole = |(depth, k, t, ball): (f64, usize, f64, usize), what: &str| {
        assert!(depth > 0.5, "the deepest {what} has {depth} of it under the map");
        let pic = picture(k);
        let m = pic.record();
        let view = pic.camera(t);
        let (page, _) = pic.draw(picture_time(m, t), view);
        let (frame, log) = pic.at(t);
        assert!(
            log.boxes.iter().all(|b| b.info != "mini-map"),
            "{}: the map drawn over the {what} at {t} s",
            name(m)
        );
        // a number's box, with its dark line round it
        let numbered = |x: i32, y: i32| {
            (log.boxes.iter()).any(|b| {
                b.kind == Kind::Label && (b.x0 - 2..=b.x1 + 2).contains(&x) && (b.y0 - 2..=b.y1 + 2).contains(&y)
            })
        };
        let b = &m.balls[ball];
        let (sx, sy) = to_screen(view, b.x, b.y);
        let r = BALL_R * view.2;
        let (mut inside, mut shown) = (0, 0);
        for y in y0..y1 {
            for x in x0..x1 {
                let (dx, dy) = (f64::from(x) + 0.5 - sx, f64::from(y) + 0.5 - sy);
                if dx * dx + dy * dy <= r * r && !numbered(x, y) {
                    inside += 1;
                    shown += usize::from(frame.px(x as usize, y as usize) == page.px(x as usize, y as usize));
                }
            }
        }
        assert!(
            inside > 100 && shown == inside,
            "{} at {t} s: {shown} of the {inside} pixels of the {what} (ball {ball}) in the map's corner show it",
            name(m)
        );
    };
    shows_whole(deepest.expect("a whole-page aim"), "whole-page shooter");
    shows_whole(deepest_hit.expect("a hit zoomed in"), "ball hit zoomed in");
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
