//! The TIMPANI's second form: its loop against the beat, the cow, its three specials one at a time, and, against every
//! fighter of the rosters, that nobody ever leaves the ring or is left held by what it does.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

const NAME: &str = "TIMPANI";

/// Every fighter of the rosters.
fn everyone() -> Vec<FighterCfg> {
    let mut all = parse_roster(include_str!("../../../../bf-content/data/roster.json")).expect("the roster loads");
    for more in [
        include_str!("../../../../bf-content/data/roster_new.json"),
        include_str!("../../../../bf-content/data/roster_dev.json"),
    ] {
        all.extend(parse_roster(more).expect("the roster loads"));
    }
    all
}

/// The Timpani and an opponent from the rosters.
fn pair(other: &str) -> [FighterCfg; 2] {
    let all = everyone();
    let find = |name: &str| {
        all.iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("{name} is not in the rosters"))
            .clone()
    };
    [find(NAME), find(other)]
}

/// Plays a rework fight of at most `secs` seconds in which the Timpani, fighter `k`, has form `form`, with the damage at
/// the 0.45 fights are made with, looking at it after every step.
fn play(
    p: &[FighterCfg; 2],
    k: usize,
    seed: u64,
    form: i64,
    secs: f64,
    mut look: impl FnMut(&Fight),
) -> (Vec<Event>, f64, f64) {
    let mut setup = testing::bare_setup(p, seed);
    let mut forms = [1, 1];
    forms[k] = form;
    let rules = BTreeMap::from([
        ("dmg_scale".to_string(), Value::Float(0.45)),
        ("rework".to_string(), Value::Int(2)),
        ("forms".to_string(), Value::List(forms.map(Value::Int).to_vec())),
    ]);
    setup.rules.apply(&rules).unwrap();
    let mut f = testing::fight(&setup, false);
    let mut sched = Schedule::new(&mut f);
    while f.t < f.rules.t_fight + secs {
        sched.step(&mut f);
        look(&f);
        if f.winner.is_some() {
            // a little more: it lets go of everything the moment it is over
            for _ in 0..30 {
                sched.step(&mut f);
                look(&f);
            }
            break;
        }
    }
    (f.events.clone(), f.rules.t_fight, f.rules.beat)
}

fn num(e: &Event, i: usize) -> f64 {
    match e.fields[i] {
        Value::Float(x) => x,
        Value::Int(n) => n as f64,
        _ => panic!("field {i} of {} is no number", e.kind),
    }
}

fn seen<'e>(events: &'e [Event], kind: &str) -> Vec<&'e Event> {
    events.iter().filter(|e| e.kind == kind).collect()
}

fn hits(events: &[Event], how: &str) -> usize {
    events
        .iter()
        .filter(|e| e.kind == "hit" && e.fields.get(5) == Some(&Value::Str(how.to_string())))
        .count()
}

/// Beats into the bar of an event (a hair before a bar counts as its first beat).
fn into_bar(t0: f64, beat: f64, e: &Event) -> f64 {
    ((e.t - t0) / beat + 0.05).rem_euclid(BAR) - 0.05
}

#[test]
fn it_is_the_timpanis_newest_form_and_the_first_has_none_of_it() {
    assert_eq!(crate::brain::starter::latest_form(NAME), FORM);
    let (ev, ..) = play(&pair("TRUMPET"), 0, 1, 1, 20.0, |f| assert!(!on(f, 0)));
    assert!(!ev.iter().any(|e| e.kind.starts_with("tk")), "form 1 has a saucer");
    assert!(
        ev.iter().any(|e| e.kind == "kettle_boom"),
        "form 1 has lost its kettles"
    );
    let (ev, ..) = play(&pair("TRUMPET"), 0, 1, 2, 20.0, |f| assert!(on(f, 0) && !on(f, 1)));
    assert!(
        !ev.iter().any(|e| e.kind == "kettle_boom"),
        "form 2 still has kettles on the floor"
    );
}

#[test]
fn the_loop_keeps_to_the_bar_and_its_blow_is_on_the_one() {
    let mut booms = 0;
    for (who, seed) in [("TARGET DUMMY", 1), ("TRUMPET", 2), ("SOUSAPHONE", 3), ("PIANO", 4)] {
        let (ev, t0, beat) = play(&pair(who), 0, seed, 2, 40.0, |_| {});
        for (kind, at) in [
            ("tk_bom", 0.0),
            ("tk_ram", RAM),
            ("tkb_start", 0.0),
            ("tkc_start", 0.0),
            ("tkd_start", 0.0),
        ] {
            for e in seen(&ev, kind) {
                let m = into_bar(t0, beat, e);
                assert!((m - at).abs() < 0.05, "{who}: {kind} at beat {m}, not {at}");
            }
        }
        booms += seen(&ev, "tk_bom").len();
        // what it catches comes down where and when it said
        let mut due: Option<(f64, V2)> = None;
        for e in &ev {
            match e.kind.as_str() {
                "tk_catch" => due = Some((e.t + num(e, 6), [num(e, 3), num(e, 4)])),
                "tk_slip" | "tkb_start" | "tkc_start" => due = None,
                "tk_bom" => {
                    if let Some((t, p)) = due.take() {
                        assert!((e.t - t).abs() < 0.03, "{who}: a drop {:.2} s off its beat", e.t - t);
                        assert!(geom::norm(geom::sub([num(e, 1), num(e, 2)], p)) < 0.05, "{who}");
                    }
                }
                _ => {}
            }
        }
    }
    assert!(booms >= 24, "only {booms} in four fights");
}

#[test]
fn there_is_one_cow_and_it_stays_in_the_ring() {
    let (mut slung, mut on_top, mut shoved) = (0, 0, 0);
    for (who, seed) in [("TRUMPET", 1), ("TUBA", 2), ("FLUTE", 3), ("DRUMS", 4), ("CELLO", 5)] {
        let (ev, ..) = play(&pair(who), 0, seed, 2, 50.0, |f| {
            let c = &f.brain.timpani[0].cow;
            let l = f.rules.a;
            assert!(c.p[0].abs() < l && c.p[1].abs() < l, "{who}: the cow is at {:?}", c.p);
            assert!(c.h >= 0.0 && c.h.is_finite(), "{who}: the cow is {} high", c.h);
            shoved += usize::from(matches!(c.doing, cow::Doing::Slides(..)));
        });
        slung += seen(&ev, "tk_sling").len();
        on_top += hits(&ev, "cowdrop");
    }
    assert!(slung >= 2, "slung {slung} times");
    assert!(on_top >= 5, "it landed on the enemy {on_top} times");
    assert!(shoved > 0, "nothing ever tipped it over");
}

/// The specials: each from its start to its end with its marks on their beats, and no knock-out before its last blow.
#[test]
fn the_specials_keep_their_beats_and_knock_out_only_with_their_last_blow() {
    let mut whole = [0; 4];
    for (who, seed) in [
        ("TARGET DUMMY", 1),
        ("TRUMPET", 1),
        ("TRUMPET", 2),
        ("PIANO", 2),
        ("CLARINET", 1),
        ("TUBA", 3),
        ("ALTO SAX", 1),
        ("SYNTH", 5),
    ] {
        let (ev, _, beat) = play(&pair(who), 0, seed, 2, 90.0, |_| {});
        let ko = ev.iter().find(|e| e.kind == "ko").map(|e| e.t);
        for (start, end, marks, last) in [
            (
                "tkb_start",
                holy::BURST,
                &[("tkb_out", holy::OUT), ("tkb_moo", holy::MOO)][..],
                holy::BURST,
            ),
            ("tkc_start", crop::END, &[("tkc_stamp", crop::STAMP)][..], crop::BLOW),
            (
                "tkd_start",
                mother::END,
                &[
                    ("tkd_dock", mother::DOCK),
                    ("tkd_tip", mother::TIP),
                    ("tkd_through", mother::THROUGH),
                    ("tkd_rip", mother::RIP),
                    ("tkd_crash", mother::CRASH),
                ][..],
                mother::CRASH,
            ),
        ] {
            for s in seen(&ev, start) {
                let until = s.t + end * beat;
                let broke = seen(&ev, "tk_slip").iter().any(|e| e.t > s.t && e.t < until);
                if broke || ev.last().unwrap().t < until {
                    continue;
                }
                for (kind, at) in marks {
                    let n = seen(&ev, kind)
                        .into_iter()
                        .filter(|e| (e.t - s.t - at * beat).abs() < 0.03)
                        .count();
                    assert_eq!(n, 1, "{who}: {kind} at beat {at}");
                }
                if let Some(t) = ko.filter(|t| (s.t + 0.05..until).contains(t)) {
                    let into = (t - s.t) / beat;
                    assert!(into > last - 0.05, "{who}: a knock-out at beat {into} of {start}");
                }
                whole[match start {
                    "tkb_start" => 0,
                    "tkd_start" => 3,
                    _ => 1 + num(s, 1) as usize,
                }] += 1;
            }
        }
    }
    assert!(whole.iter().all(|n| *n >= 1), "whole ones: {whole:?}");
}

/// Against everybody, from either side: nobody leaves the ring, its specials go one at a time, what it holds it lets go,
/// and the fight goes on: it does not wait for ever for anything.
#[test]
fn against_everybody_nobody_leaves_the_ring_or_is_left_held() {
    let all = everyone();
    let one = |who: &str| {
        let [me, foe] = pair(who);
        for (k, p) in [(0, [me.clone(), foe.clone()]), (1, [foe, me])] {
            let mut since = None::<f64>;
            let mut end = false;
            let (ev, _, beat) = play(&p, k, 5 + k as u64, 2, 60.0, |f| {
                let s = &f.brain.timpani[k];
                let many = [s.holy.is_some(), s.crop.is_some(), s.mother.is_some()];
                assert!(many.iter().filter(|x| **x).count() <= 1, "{who}: two specials at once");
                let lim = f.rules.a + 0.05;
                for (i, b) in f.balls.iter().enumerate() {
                    assert!(b.p[0].is_finite() && b.v[0].is_finite(), "{who}");
                    if s.pin.is_some() || (i == k && !lost(f, k)) {
                        assert!(
                            b.p[0].abs() < lim && b.p[1].abs() < lim,
                            "{who}: {i} (the Timpani is {k}) at {:?}, {:.2} s",
                            b.p,
                            f.t
                        );
                    }
                }
                since = if s.pin.is_some() { since.or(Some(f.t)) } else { None };
                if let Some(t) = since {
                    assert!(f.t - t < 14.0 * f.rules.beat, "{who}: held for ever");
                }
                end = f.winner.is_some() && (s.pin.is_some() || busy(f, k) || s.light);
            });
            assert!(!end, "{who}: it still holds something when the fight is over");
            // its blow never stays away for long (the Vibraphone stands on a post outside the ring for a while)
            let mut last = 0.0;
            for e in &ev {
                if matches!(
                    e.kind.as_str(),
                    "tk_bom" | "tk_ram" | "tk_skid" | "tkb_slam" | "tkc_slam" | "tkc_park" | "tkd_crash"
                ) {
                    last = e.t;
                }
                assert!(
                    e.t - last < 30.0 * beat,
                    "{who}: nothing for {:.1} s at {:.1} s",
                    e.t - last,
                    e.t
                );
            }
        }
    };
    std::thread::scope(|scope| {
        for lane in 0..4 {
            let (all, one) = (&all, &one);
            scope.spawn(move || {
                for o in all.iter().skip(lane).step_by(4).filter(|o| o.name != NAME) {
                    one(&o.name);
                }
            });
        }
    });
}
