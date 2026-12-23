//! Fights for the Trombone's second form, the artist: its beats, its paint, its three specials, and that the starter
//! Trombone is left alone.
use std::collections::BTreeMap;

use bf_core::dmath;
use bf_core::event::Event;

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// TROMBONE and an opponent from the rosters.
fn pair(other: &str) -> [FighterCfg; 2] {
    let mut all = parse_roster(include_str!("../../../../bf-content/data/roster.json")).expect("the roster loads");
    for more in [
        include_str!("../../../../bf-content/data/roster_new.json"),
        include_str!("../../../../bf-content/data/roster_dev.json"),
    ] {
        all.extend(parse_roster(more).expect("the roster loads"));
    }
    let find = |name: &str| all.iter().find(|f| f.name == name).expect("in the rosters").clone();
    [find(NAME), find(other)]
}

/// A rework fight with the Trombone (left) in the form `form`.
fn rework(pair: &[FighterCfg; 2], seed: u64, form: i64) -> Setup<'_> {
    let mut setup = testing::bare_setup(pair, seed);
    let forms = Value::List(vec![Value::Int(form), Value::Int(1)]);
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(2)),
            ("forms".to_string(), forms),
        ]))
        .expect("rules");
    setup
}

/// Steps a fight against `other` for `secs`, hands it to `look` after every step, and gives its events and the length of a
/// beat.
fn play(other: &str, seed: u64, secs: f64, mut look: impl FnMut(&mut Fight)) -> (Vec<Event>, f64) {
    let p = pair(other);
    let setup = rework(&p, seed, FORM);
    let mut f = testing::fight(&setup, false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..(secs / f.rules.dt) as usize {
        sched.step(&mut f);
        look(&mut f);
    }
    (f.events.clone(), f.rules.beat)
}

fn of<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind).collect()
}

/// The one event of its kind after `t`, if there is one.
fn next<'e>(events: &'e [Event], kind: &str, t: f64) -> Option<&'e Event> {
    events.iter().find(|e| e.kind == kind && e.t > t - 1e-9)
}

/// The names of the hits it lands.
fn hits(events: &[Event]) -> Vec<&str> {
    let how = |e: &'_ Event| e.fields.iter().position(|v| matches!(v, Value::Str(_)));
    events
        .iter()
        .filter(|e| e.kind == "hit")
        .filter_map(|e| match &e.fields[how(e)?] {
            Value::Str(s) => Some(s.as_str()),
            _ => None,
        })
        .collect()
}

/// Makes it low after three seconds.
fn low(f: &mut Fight) {
    if f.t > f.rules.t_fight + 3.0 {
        f.balls[0].hp = f.balls[0].hp.min(20.0);
    }
}

/// The SPLAT is on the beat after the wrong turn, the BONK two beats after the SPLAT, and nothing comes in between.
#[test]
fn the_gesture_keeps_its_beats() {
    for (other, seed) in [("CLARINET", 3), ("TRUMPET", 2), ("PICCOLO", 4)] {
        let (events, beat) = play(other, seed, 30.0, |_| {});
        let winds = of(&events, "tb_wind");
        let zero = winds[0].f(3);
        let mut whole = 0;
        for w in &winds {
            let t0 = w.f(3);
            let on = (t0 - zero) / beat;
            assert!(
                (on - on.round()).abs() < 0.03,
                "{other}: it begins off the beat at {t0}"
            );
            assert!(
                (w.f(8) - t0 - SPLAT * beat).abs() < 1e-6,
                "{other}: {} after {t0}",
                w.f(8)
            );
            let done = |kind: &str| next(&events, kind, t0).map_or(f64::MAX, |e| e.t);
            let (splat, look, bonk) = (done("tb_splat"), done("tb_look"), done("tb_bonk"));
            let off = done("tb_off")
                .min(done("tba_start"))
                .min(done("tbb_start"))
                .min(done("tbc_start"));
            if bonk < off && splat < bonk && bonk - t0 < 4.0 * beat {
                assert!(
                    (splat - t0 - SPLAT * beat).abs() < 0.03,
                    "{other}: SPLAT {}",
                    splat - t0
                );
                assert!((look - t0 - LOOK * beat).abs() < 0.03, "{other}: look {}", look - t0);
                assert!((bonk - t0 - BONK * beat).abs() < 0.03, "{other}: BONK {}", bonk - t0);
                whole += 1;
            }
        }
        assert!(whole >= 3, "{other}: {whole} whole gestures");
    }
}

/// Every BONK sends the enemy off on a stroke of the painting; every third is the full brush, which is wider and longer;
/// and no two strokes one after the other have the same paint, unless there was not enough of it, which it never finds twice running.
#[test]
fn every_third_is_the_full_brush() {
    let (events, _) = play("TARGET DUMMY", 2, 40.0, |_| {});
    let bonks = of(&events, "tb_bonk");
    let strokes: Vec<&Event> = of(&events, "tb_stroke");
    assert!(bonks.len() >= 6, "{} bonks", bonks.len());
    for (i, b) in bonks.iter().enumerate() {
        assert_eq!(b.i(7) == 1, (i + 1) % 3 == 0, "BONK {i}");
    }
    let mut last = None;
    let mut more = false;
    for s in strokes.iter().filter(|s| s.i(4) < 3) {
        assert_eq!(last == Some(s.i(4)), more, "the paint of stroke {}", s.i(3));
        last = Some(s.i(4));
        let dry = next(&events, "tb_dry", s.t).map_or(f64::MAX, |e| e.t);
        let verdict = of(&events, "tb_verdict").into_iter().find(|e| (e.t - dry).abs() < 1e-6);
        let again = verdict.is_some_and(|e| e.i(3) == 1);
        assert!(!(more && again), "the same paint a third time, stroke {}", s.i(3));
        more = again;
        let long = next(&events, "tb_dry", s.t).map(|d| d.f(6));
        if let Some(long) = long {
            let full = (s.f(5) - FULL_WIDE).abs() < 1e-9;
            assert!(full || (s.f(5) - WIDE).abs() < 1e-9);
            assert!(!full || long > 6.0, "a full brush of {long}");
        }
    }
    assert!(hits(&events).contains(&"rope_slam"));
}

/// Whoever stands still is painted nearly every time.
#[test]
fn standing_still_is_a_mistake() {
    let (events, _) = play("TARGET DUMMY", 5, 40.0, |_| {});
    let (winds, splats, bonks) = (of(&events, "tb_wind"), of(&events, "tb_splat"), of(&events, "tb_bonk"));
    assert!(
        splats.len() * 10 >= winds.len() * 9 && bonks.len() * 10 >= winds.len() * 8,
        "{} splats and {} bonks of {}",
        splats.len(),
        bonks.len(),
        winds.len()
    );
}

/// Whoever hits it hard while it strolls gets the brush, not oftener than every nine beats.
#[test]
fn the_brush_clips_whoever_hits_it() {
    let mut clips = 0;
    for (other, seed) in [("CLARINET", 3), ("DRUMS", 2), ("BASS DRUM", 5), ("TUBA", 1)] {
        let (events, beat) = play(other, seed, 26.0, |_| {});
        let at: Vec<f64> = of(&events, "tb_clip").iter().map(|e| e.t).collect();
        assert!(
            at.windows(2).all(|w| w[1] - w[0] > (CLIP_GAP - 0.1) * beat),
            "{other}: {at:?}"
        );
        clips += at.len();
    }
    assert!(clips >= 2, "{clips} clips");
}

/// SAD TROMBONE plays its beats, one mark on each, and cannot take the last of the enemy's health before the end.
#[test]
fn the_sad_face_is_always_finished() {
    let mut left = f64::MAX;
    let (events, beat) = play("TARGET DUMMY", 2, 30.0, |f| {
        if let Some(face) = &f.brain.trombone[0].face {
            f.balls[1].hp = f.balls[1].hp.min(3.0);
            if f.brain.trombone[0].faces == 1 && f.t < face.t0 + (face::OFF - 0.2) * f.rules.beat {
                left = left.min(f.balls[1].hp);
            }
        }
    });
    assert!(left > 0.0 && left < 3.0, "{left}");
    let start = of(&events, "tba_start")[0];
    let beats = |e: &Event| (e.t - start.t) / beat;
    let marks: Vec<f64> = of(&events, "tba_mark").iter().take(3).map(|e| beats(e)).collect();
    for (m, want) in marks.iter().zip([face::EYES[0], face::EYES[1], face::TEAR]) {
        assert!((m - want).abs() < 0.08, "{marks:?}");
    }
    assert!((beats(of(&events, "tba_splat")[0]) - face::STICKS).abs() < 0.1);
    assert!((beats(of(&events, "tba_off")[0]) - face::OFF).abs() < 0.08);
}

/// LOOK DOWN: the enemy fights on over the hole, looks down, falls, and lands beside no hole at all; from the second time
/// on it falls twice.
#[test]
fn it_only_falls_once_it_has_looked_down() {
    let (events, beat) = play("TARGET DUMMY", 2, 60.0, |f| {
        f.balls[1].hp = f.balls[1].hp.max(60.0);
    });
    let starts = of(&events, "tbb_start");
    assert!(starts.len() >= 2, "{} holes", starts.len());
    for (i, s) in starts.iter().take(2).enumerate() {
        let (Some(under), Some(oh), Some(thud)) = (
            next(&events, "tbb_under", s.t),
            next(&events, "tbb_oh", s.t),
            next(&events, "tbb_thud", s.t),
        ) else {
            panic!("the hole at {} was not finished", s.t)
        };
        assert!(
            oh.t - under.t > 1.7 * beat,
            "it looks down {} beats after",
            (oh.t - under.t) / beat
        );
        let falls: Vec<&Event> = of(&events, "tbb_fall")
            .into_iter()
            .filter(|e| e.t > s.t && e.t < thud.t)
            .collect();
        assert_eq!(falls.len(), i + 1, "the falls of the hole at {}", s.t);
        assert!(falls[0].f(3) - oh.t > 0.9 * beat);
        assert!(thud.f(3).abs() < 3.0 && thud.f(4).abs() < 3.0);
        // the hole is still there, beside it
        let hole = of(&events, "tbb_at").into_iter().rfind(|e| e.t < thud.t).unwrap();
        let far = dmath::hypot(hole.f(3) - thud.f(3), hole.f(4) - thud.f(4));
        assert!(far > hole::WIDE, "the hole is {far} from where it lands");
    }
}

/// JUST PAINT comes once, when it is low; its train comes on its beat; and nothing can hit the artist in its tunnel.
#[test]
fn just_paint_comes_once() {
    for (other, seed) in [("TARGET DUMMY", 2), ("CLARINET", 3), ("TUBA", 4)] {
        let mut was = None;
        let (events, beat) = play(other, seed, 26.0, |f| {
            low(f);
            f.balls[1].hp = f.balls[1].hp.max(40.0);
            f.balls[0].hp = f.balls[0].hp.max(5.0);
            let hp = f.balls[0].hp;
            if gone(f, 0) {
                assert!(was.is_none_or(|w| hp >= w), "{other}: hit in the tunnel at {}", f.t);
                was = Some(hp);
            } else {
                was = None;
            }
        });
        let start = of(&events, "tbc_start");
        assert_eq!(start.len(), 1, "{other}");
        for (kind, beats) in [
            ("tbc_in", train::IN),
            ("tbc_lock", train::LOCK),
            ("tbc_out", train::TRAIN),
        ] {
            let e = of(&events, kind);
            assert_eq!(e.len(), 1, "{other}: {kind}");
            assert!(
                (e[0].t - start[0].t - beats * beat).abs() < 0.05,
                "{other}: {kind} at {}",
                (e[0].t - start[0].t) / beat
            );
        }
        assert_eq!(of(&events, "tbc_end").len(), 1, "{other}");
    }
}

/// Its specials come one at a time, whoever it carries stays inside the ropes, and it lets go of everybody in the end.
#[test]
fn it_carries_nobody_out_of_the_ring() {
    for (other, seed) in [
        ("CLARINET", 3),
        ("TUBA", 5),
        ("CELLO", 2),
        ("BASSOON", 4),
        ("GLOCKENSPIEL", 1),
        ("SOPRILLO SAX", 2),
    ] {
        play(other, seed, 34.0, |f| {
            let s = &f.brain.trombone[0];
            let n = usize::from(s.face.is_some()) + usize::from(s.hole.is_some()) + usize::from(s.train.is_some());
            assert!(n <= 1, "{other} at {}", f.t);
            for k in 0..2 {
                let (p, lim) = (f.balls[k].p, f.rules.a - radius(f, k));
                // (it walks through the ropes only into its own canvas)
                let mine = if k == 0 {
                    s.me.is_some() && s.train.is_none()
                } else {
                    s.foe.is_some()
                };
                assert!(p[0].is_finite() && p[1].is_finite());
                assert!(
                    !mine || p[0].abs().max(p[1].abs()) < lim + 0.25,
                    "{other}: {k} at {p:?}, {}",
                    f.t
                );
            }
            if s.foe.is_none() && n == 0 && s.flight.is_none() {
                assert_eq!(s.does, 0, "{other} at {}", f.t);
            }
        });
    }
}

/// In a ring too small for them its specials wait.
#[test]
fn a_small_ring_has_no_room_for_its_specials() {
    let (events, _) = play("TARGET DUMMY", 2, 24.0, |f| {
        f.rules.a = ROOM - 0.1;
        low(f);
    });
    for kind in ["tba_start", "tbb_start", "tbc_start"] {
        assert!(of(&events, kind).is_empty(), "{kind}");
    }
    assert!(of(&events, "tb_bonk").len() >= 3, "but it goes on painting");
}

/// The starter Trombone, its first form, still thrusts its slide.
#[test]
fn the_first_form_is_left_alone() {
    let p = pair("CLARINET");
    let setup = rework(&p, 3, 1);
    let mut f = testing::fight(&setup, false);
    let mut sched = Schedule::new(&mut f);
    for _ in 0..(12.0 / f.rules.dt) as usize {
        sched.step(&mut f);
    }
    assert!(!on(&f, 0));
    assert!(
        f.events.iter().all(|e| !e.kind.starts_with("tb")),
        "the artist is a second form"
    );
}
