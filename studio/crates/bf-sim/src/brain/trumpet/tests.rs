//! Fights for the Trumpet's second form, the herald: its beats, its carpets, its honours, its three specials, and that the
//! starter Trumpet is left alone.
use std::collections::BTreeMap;

use bf_core::dmath;
use bf_core::event::Event;

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// TRUMPET and an opponent from the rosters.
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

/// A rework fight with the Trumpet (left) in the form `form`.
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

/// Keeps both alive.
fn alive(f: &mut Fight) {
    for b in &mut f.balls {
        b.hp = b.hp.max(45.0);
    }
}

/// A phrase begins on the first or the third beat of a bar; the kick is a beat later, the TAAA on its beat or, held, up to two
/// beats after it.
#[test]
fn a_phrase_keeps_its_beats() {
    for (other, seed) in [("CLARINET", 3), ("TROMBONE", 2), ("PICCOLO", 4)] {
        let (events, beat) = play(other, seed, 30.0, |_| {});
        let starts = of(&events, "tp_start");
        let zero = starts[0].f(4);
        let mut whole = 0;
        for (i, s) in starts.iter().enumerate() {
            let t0 = s.f(4);
            let on = (t0 - zero) / (2.0 * beat);
            assert!(
                (on - on.round()).abs() < 0.03,
                "{other}: it begins off the beat at {t0}"
            );
            assert!((s.t - t0).abs() < 0.03, "{other}: {} for {t0}", s.t);
            let until = starts.get(i + 1).map_or(f64::MAX, |n| n.t);
            let within = |kind: &str| next(&events, kind, t0).filter(|e| e.t < until);
            if s.i(3) == 0
                && let Some(kick) = within("tp_kick")
            {
                assert!(
                    (kick.t - t0 - KICK * beat).abs() < 0.03,
                    "{other}: the kick {}",
                    kick.t - t0
                );
            }
            let last = events
                .iter()
                .find(|e| e.kind == "tp_ta" && e.i(3) == 2 && e.t > t0 && e.t < until);
            if let Some(e) = last {
                let late = (e.t - s.f(7)) / beat;
                let wraps = within("tp_wrap").is_some();
                assert!(
                    wraps || (-0.03..=LATE + 0.05).contains(&late),
                    "{other}: the TAAA {late} beats late"
                );
                assert!(
                    ((late * 2.0).round() - late * 2.0).abs() < 0.12,
                    "{other}: off the grid by {late}"
                );
                whole += 1;
            }
        }
        assert!(whole >= 2, "{other}: {whole} whole phrases");
    }
}

/// The roll finds most enemies, however they move; and so does the TAAA.
#[test]
fn seven_in_ten_carpets_arrive() {
    let (mut drops, mut bowls, mut taaas) = (0, 0, 0);
    for (i, other) in [
        "CLARINET",
        "FLUTE",
        "PICCOLO",
        "TUBA",
        "VIOLIN",
        "SNARE DRUM",
        "CORNET",
        "PIANO",
        "UKULELE",
        "BASSOON",
    ]
    .into_iter()
    .enumerate()
    {
        let (events, _) = play(other, 3 + i as u64, 34.0, |_| {});
        drops += of(&events, "tp_drop").len();
        bowls += of(&events, "tp_bowl").len();
        taaas += events
            .iter()
            .filter(|e| e.kind == "tp_ta" && e.i(3) == 2 && e.i(8) == 1)
            .count();
    }
    assert!(bowls * 10 >= drops * 7, "{bowls} of {drops} rolls");
    assert!(taaas * 10 >= drops * 7, "{taaas} TAAAs, {drops} rolls");
}

/// An enemy that stands on an old carpet is pulled in on it, right in front of the gloves; at most two carpets lie.
#[test]
fn old_carpets_are_pulled() {
    let mut pulls = 0;
    for (other, seed) in [("TARGET DUMMY", 2), ("OCTOBASS", 3), ("PIANO", 4), ("UKULELE", 5)] {
        let (events, _) = play(other, seed, 40.0, |f| {
            alive(f);
            assert!(f.brain.trumpet[0].lanes.len() <= LIE);
        });
        for y in of(&events, "tp_yank").into_iter().filter(|e| e.i(12) == 1) {
            let Some(ta) = next(&events, "tp_ta", y.t) else {
                continue;
            };
            let d = dmath::hypot(ta.f(4) - y.f(8), ta.f(5) - y.f(9));
            assert!(d < 0.1, "{other}: it comes to rest {d} beside the gloves");
            pulls += 1;
        }
    }
    assert!(pulls >= 3, "{pulls} pulls");
}

/// The first TAAA brings the plume, the next ones medals; they make the enemy slower and slower, and nobody takes them off
/// again.
#[test]
fn honours_are_heavy() {
    let mut slowest = f64::MAX;
    let (events, _) = play("PIANO", 3, 30.0, |f| {
        alive(f);
        let b = &f.balls[1];
        if b.slow > 0.0 && b.slow_mult > 0.7 {
            slowest = slowest.min(b.slow_mult);
        }
    });
    let got = of(&events, "tp_honour");
    assert!(got.len() >= 3, "{} honours", got.len());
    assert!(got[0].i(3) == Honour::Plume as i64 || got[0].i(3) == Honour::Helmet as i64);
    assert!(got.iter().filter(|e| e.i(3) == Honour::Plume as i64).count() <= 1);
    assert!(slowest < 1.0 - 2.5 * HEAVY, "{slowest}");
}

/// KNIGHTY KNIGHT: two tings and then the BONK, and from the second time on one ting more; the tings cannot take the last of
/// the enemy's health.
#[test]
fn the_third_ting_is_none() {
    let mut left = f64::MAX;
    let (events, beat) = play("TARGET DUMMY", 2, 60.0, |f| {
        alive(f);
        if let Some(h) = &f.brain.trumpet[0].knight {
            f.balls[1].hp = f.balls[1].hp.min(1.0);
            if h.flat.is_none() {
                left = left.min(f.balls[1].hp);
            }
            if h.flat.is_some() {
                f.balls[1].hp = 60.0;
            }
        }
    });
    let starts = of(&events, "tpa_start");
    let bonks = of(&events, "tpa_bonk");
    assert!(!starts.is_empty(), "{:?}", hits(&events));
    assert!(left > 0.0, "{left}");
    for (i, (s, b)) in starts.iter().zip(&bonks).enumerate() {
        let tings = of(&events, "tpa_ting")
            .into_iter()
            .filter(|e| e.t >= s.t && e.t < b.t)
            .count();
        assert_eq!(tings, if i == 0 { 2 } else { 3 }, "knighthood {i}");
        let due = knight::BONK + if i == 0 { 0.0 } else { 1.0 };
        assert!(
            (b.t - s.f(3) - due * beat).abs() < 0.03,
            "the BONK {}",
            (b.t - s.f(3)) / beat
        );
        if b.i(5) == 1 {
            let up = next(&events, "tpa_up", b.t).expect("it pops up again");
            assert!((up.t - b.t - knight::UP * beat).abs() < 0.05);
        }
    }
}

/// GUARD OF HONOR: to the near end, up past two pairs that bat and one that does not, the TAAA, and back into the ropes.
#[test]
fn the_third_pair_stands_to_attention() {
    let mut seen = 0;
    for (other, seed) in [("TARGET DUMMY", 2), ("PIANO", 3), ("UKULELE", 4)] {
        let (events, beat) = play(other, seed, 50.0, alive);
        for s in of(&events, "tpb_start") {
            let (Some(down), Some(blow), Some(slam)) = (
                next(&events, "tpb_down", s.t),
                next(&events, "tpb_taaa", s.t),
                next(&events, "tpb_slam", s.t),
            ) else {
                continue;
            };
            let y = |e: &Event| geom::dot([e.f(3), e.f(4)], D2);
            assert!(
                y(down) > 1.5 && y(blow) < -0.2 && y(slam) > 1.5,
                "{} {} {}",
                y(down),
                y(blow),
                y(slam)
            );
            assert!((blow.t - s.f(3) - guard::TAAA * beat).abs() < 0.03);
            let pairs: Vec<i64> = of(&events, "tpb_pair")
                .into_iter()
                .filter(|e| e.t > s.t && e.t < blow.t)
                .map(|e| e.i(4))
                .collect();
            assert_eq!(pairs, [1, 1, 0], "{other}");
            seen += 1;
        }
    }
    assert!(seen >= 3, "{seen} avenues");
}

/// IF THE CROWN FITS comes once, when it is low; the enemy stays under the crown, and alive until it fits.
#[test]
fn the_crown_comes_once_and_fits() {
    for (other, seed) in [("TARGET DUMMY", 2), ("CLARINET", 3), ("TUBA", 4), ("FLUTE", 6)] {
        let mut out: f64 = 0.0;
        let (events, _) = play(other, seed, 34.0, |f| {
            low(f);
            f.balls[0].hp = f.balls[0].hp.max(5.0);
            if let Some(h) = &f.brain.trumpet[0].crown {
                if h.caged {
                    let d = far(f.balls[1].p, h.c) + radius(f, 1);
                    let over = d - crown::WIDE[h.knocks.min(3)];
                    out = out.max(over);
                }
                if !h.fits {
                    assert!(f.balls[1].hp > 0.0, "{other}: gone before it fits");
                    f.balls[1].hp = f.balls[1].hp.min(9.0);
                }
            } else {
                f.balls[1].hp = f.balls[1].hp.max(40.0);
            }
        });
        assert_eq!(of(&events, "tpc_start").len(), 1, "{other}");
        assert_eq!(of(&events, "tpc_fits").len(), 1, "{other}");
        assert_eq!(of(&events, "tpc_knock").len(), 3, "{other}");
        assert!(out < 0.45, "{other}: {out} outside the crown");
    }
}

/// Its specials come one at a time, whoever it carries stays inside the ropes, nobody jumps, and it lets go of everybody in
/// the end.
#[test]
fn it_carries_nobody_out_of_the_ring() {
    for (other, seed) in [
        ("CLARINET", 3),
        ("TUBA", 5),
        ("CELLO", 2),
        ("BASSOON", 4),
        ("GLOCKENSPIEL", 1),
        ("SOPRILLO SAX", 2),
        ("PIANO", 7),
    ] {
        let mut was: Option<([V2; 2], [bool; 2])> = None;
        play(other, seed, 40.0, |f| {
            if f.t > f.rules.t_fight + 15.0 {
                low(f);
            }
            let s = &f.brain.trumpet[0];
            let n = usize::from(s.knight.is_some()) + usize::from(s.guard.is_some()) + usize::from(s.crown.is_some());
            assert!(n <= 1, "{other} at {}", f.t);
            for k in 0..2 {
                let (p, lim) = (f.balls[k].p, f.rules.a - radius(f, k));
                // (over the ropes and back only with its great roll)
                let mine = if k == 0 {
                    s.me.is_some() && s.crown.is_none()
                } else {
                    s.foe.is_some()
                };
                assert!(p[0].is_finite() && p[1].is_finite());
                assert!(
                    !mine || p[0].abs().max(p[1].abs()) < lim + 0.25,
                    "{other}: {k} at {p:?}, {}",
                    f.t
                );
                if let Some((w, held)) = was
                    && mine
                    && held[k]
                {
                    let d = far(p, w[k]);
                    assert!(d < 40.0 * f.rules.dt, "{other}: {k} jumps {d} at {}", f.t);
                }
            }
            was = Some(([f.balls[0].p, f.balls[1].p], [s.me.is_some(), s.foe.is_some()]));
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
    for kind in ["tpa_start", "tpb_start", "tpc_start"] {
        assert!(of(&events, kind).is_empty(), "{kind}");
    }
    assert!(of(&events, "tp_bowl").len() >= 2, "but it goes on rolling out carpets");
}

/// The starter Trumpet, its first form, still has its valve combo.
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
        f.events.iter().all(|e| !e.kind.starts_with("tp_")),
        "the herald is a second form"
    );
    assert!(
        f.events.iter().any(|e| e.kind == "hit" && e.who() == Some(0)),
        "and the first one punches"
    );
}
