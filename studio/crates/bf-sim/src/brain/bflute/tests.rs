//! The BASS FLUTE's fight: its loop against the beat, the panels it loads, its three specials one at a time, and, against
//! every fighter of the rosters, that nobody ever leaves the ring or is left held by what it does.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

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

/// The Bass Flute and an opponent from the rosters.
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

/// Plays a fight of at most `secs` seconds under the ground rules of `rework` (0: a Classic fight), with the damage at
/// the 0.45 fights are made with, looking at it after every step.
fn play(p: &[FighterCfg; 2], seed: u64, rework: i64, secs: f64, mut look: impl FnMut(&Fight)) -> Vec<Event> {
    let mut setup = testing::bare_setup(p, seed);
    let mut rules = BTreeMap::from([("dmg_scale".to_string(), Value::Float(0.45))]);
    if rework > 0 {
        rules.insert("rework".to_string(), Value::Int(rework));
    }
    setup.rules.apply(&rules).unwrap();
    let mut f = testing::fight(&setup, false);
    let mut sched = Schedule::new(&mut f);
    while f.t < f.rules.t_fight + secs {
        sched.step(&mut f);
        look(&f);
        if f.winner.is_some_and(|_| f.balls.iter().any(|b| b.hp <= 0.0)) {
            // one step more: it lets go of everything the moment it is over
            sched.step(&mut f);
            look(&f);
            break;
        }
    }
    f.events.clone()
}

fn num(e: &Event, i: usize) -> f64 {
    match e.fields[i] {
        Value::Float(x) => x,
        Value::Int(n) => n as f64,
        _ => panic!("field {i} of {} is no number", e.kind),
    }
}

/// The Bass Flute's own events of a kind (it is fighter `k`).
fn seen<'e>(events: &'e [Event], k: i64, kind: &str) -> Vec<&'e Event> {
    events
        .iter()
        .filter(|e| e.kind == kind && e.fields.first() == Some(&Value::Int(k)))
        .collect()
}

fn hits(events: &[Event], how: &str) -> usize {
    events
        .iter()
        .filter(|e| e.kind == "hit" && e.fields.get(5) == Some(&Value::Str(how.to_string())))
        .count()
}

/// Beats into the bar, from 0 up to 4 (a hair before a bar counts as its first beat), of an event.
fn into_bar(f_t0: f64, beat: f64, e: &Event) -> f64 {
    ((e.t - f_t0) / beat + 0.03).rem_euclid(BAR) - 0.03
}

#[test]
fn a_bass_flute_is_on_in_every_fight_and_nobody_else_is() {
    let p = pair("TARGET DUMMY");
    let f = testing::fight(&testing::bare_setup(&p, 1), false);
    assert!(on(&f, 0));
    assert!(!on(&f, 1), "the opponent is no Bass Flute");
    // it was a rework fighter from its first day: it has no older form
    assert_eq!(crate::brain::starter::latest_form(NAME), 1);
    // it is frail from its first step on, and the opponent is not
    let mut n = 0;
    play(&p, 1, 2, 2.0, |f| {
        n += 1;
        if n > 1 {
            assert!(f.balls[0].resting, "nothing says how much of a hit lands on it");
            let g = f.balls[0].guard;
            assert!(
                [FRAIL, FRAIL * COVER].iter().any(|x| (g - x).abs() < 1e-12),
                "guard {g}"
            );
        }
        assert!(!f.balls[1].resting);
    });
}

#[test]
fn the_hook_keeps_to_the_bar_and_the_pop_is_on_the_one() {
    for (who, seed) in [("TARGET DUMMY", 1), ("TRUMPET", 2), ("SOUSAPHONE", 3), ("PIANO", 4)] {
        let (mut t0, mut beat) = (0.0, 0.0);
        let ev = play(&pair(who), seed, 2, 40.0, |f| {
            (t0, beat) = (f.rules.t_fight, f.rules.beat)
        });
        for (kind, at) in [
            ("bf_pop", 0.0),
            ("bf_open", 0.0),
            ("bf_furl", FURL),
            ("bf_aim", AIM),
            ("bf_lane", LOCK),
            ("bf_cast", CAST),
            ("bf_cloud", 0.0),
            ("bf_up", 0.0),
            ("bf_low", 0.0),
        ] {
            for e in seen(&ev, 0, kind) {
                let m = into_bar(t0, beat, e);
                assert!((m - at).abs() < 0.03, "{who}: {kind} at beat {m}, not {at}");
            }
        }
        assert!(seen(&ev, 0, "bf_pop").len() >= 5, "{who}: hardly a pop");
        assert!(
            !seen(&ev, 0, "bf_catch").is_empty(),
            "{who}: the J never caught anybody"
        );
    }
}

#[test]
fn what_the_j_brings_is_where_the_pop_is() {
    let ev = play(&pair("TARGET DUMMY"), 1, 2, 30.0, |_| {});
    let (mut drags, mut swings) = (0, 0);
    let mut end: Option<(V2, V2)> = None;
    for e in &ev {
        match e.kind.as_str() {
            "bf_catch" => {
                if num(e, 1) > 0.5 {
                    swings += 1;
                } else {
                    drags += 1;
                }
                end = Some(([num(e, 4), num(e, 5)], [num(e, 8), num(e, 9)]));
            }
            "bf_slip" | "bf_up" => end = None,
            "bf_pop" => {
                if let Some((to, me)) = end.take() {
                    let gap = geom::norm(geom::sub(to, me));
                    assert!(gap <= NEAR + 0.6, "brought no nearer than {gap}");
                    let at = [num(e, 1), num(e, 2)];
                    assert!(
                        geom::norm(geom::sub(at, me)) < 1e-6,
                        "the flute is not where the pull ended"
                    );
                    assert!(num(e, 7) > 0.5, "a pop missed what the J held in front of it");
                }
            }
            _ => {}
        }
    }
    assert!(drags + swings >= 3, "{drags} drags and {swings} swings");
}

#[test]
fn a_pop_loads_three_panels_and_with_all_eight_the_next_is_the_big_one() {
    let mut bigs = 0;
    for (who, seed) in [("TARGET DUMMY", 1), ("TRUMPET", 2), ("CONTRABASS", 1), ("HARP", 3)] {
        let ev = play(&pair(who), seed, 2, 40.0, |f| {
            assert!((0..=PANELS).contains(&f.brain.bflute[0].loaded));
        });
        for e in seen(&ev, 0, "bf_pop") {
            let (big, hit, before, after) = (num(e, 6) > 0.5, num(e, 7) > 0.5, num(e, 8) as i64, num(e, 9) as i64);
            assert_eq!(
                big,
                before >= PANELS,
                "{who}: the big pop is the one with every panel loaded"
            );
            let want = match (hit, big) {
                (true, true) => 0,
                (true, false) => (before + PER_POP).min(PANELS),
                _ => before,
            };
            assert_eq!(after, want, "{who}");
            bigs += i64::from(big && hit);
        }
        let big_hits = seen(&ev, 0, "bf_pop")
            .iter()
            .filter(|e| num(e, 6) > 0.5 && num(e, 7) > 0.5)
            .count();
        assert_eq!(hits(&ev, "bigpop"), big_hits, "{who}");
    }
    assert!(bigs >= 4, "only {bigs} big pops in four fights");
}

#[test]
fn just_you_rains_lends_the_umbrella_and_wrings_itself_out_once() {
    let ev = play(&pair("TARGET DUMMY"), 1, 2, 30.0, |_| {});
    let (t0, beat) = {
        let e = seen(&ev, 0, "bf_cloud")[0];
        (e.t, num(e, 3))
    };
    let mine: Vec<&Event> = ev
        .iter()
        .filter(|e| e.t >= t0 - 1e-9 && e.t < t0 + (cloud::END + 0.1) * beat)
        .collect();
    for (kind, at) in [
        ("bf_lend", cloud::LEND),
        ("bf_saved", cloud::SAVED),
        ("bf_home", cloud::HOME),
        ("bf_wring", cloud::WRING),
        ("bf_splash", cloud::SPLASH),
        ("bf_cloud_end", cloud::END - EARLY),
    ] {
        let all: Vec<_> = mine.iter().filter(|e| e.kind == kind).collect();
        assert_eq!(all.len(), 1, "{kind}");
        assert!((all[0].t - t0 - at * beat).abs() < 0.03, "{kind} is late or early");
    }
    let wet = mine.iter().filter(|e| e.kind == "bf_rain" && num(e, 3) > 0.5).count();
    assert!(wet >= 5, "the dummy, which stands still, was rained on {wet} times");
    assert!(num(mine.iter().find(|e| e.kind == "bf_splash").unwrap(), 3) > 0.5);
    // the pop is there on the next bar's first beat
    let pop = seen(&ev, 0, "bf_pop")
        .into_iter()
        .find(|e| (e.t - t0 - cloud::END * beat).abs() < 0.03);
    assert!(pop.is_some_and(|e| num(e, 7) > 0.5), "no pop after the cloud");
    // the hook rests meanwhile
    assert!(!mine.iter().any(|e| matches!(e.kind.as_str(), "bf_cast" | "bf_furl")));
}

#[test]
fn up_and_away_takes_the_enemy_out_and_drops_it_and_never_knocks_out_on_the_way() {
    let mut ups = 0;
    // (the Alto Sax, the Piano and the Synth leave things in the ring that go on hitting whoever is there)
    for (who, seed) in [
        ("TARGET DUMMY", 1),
        ("TRUMPET", 2),
        ("TUBA", 1),
        ("ALTO SAX", 1),
        ("PIANO", 2),
        ("SYNTH", 5),
    ] {
        let ev = play(&pair(who), seed, 2, 60.0, |_| {});
        let ko = ev.iter().find(|e| e.kind == "ko").map(|e| e.t);
        let last = ev.last().unwrap().t;
        for up in seen(&ev, 0, "bf_up") {
            ups += 1;
            let beat = num(up, 6);
            if last < up.t + flight::END * beat && ko.is_none() {
                continue; // the test's fight ended first
            }
            let crash = seen(&ev, 0, "bf_crash")
                .into_iter()
                .find(|e| (e.t - up.t - flight::CRASH * beat).abs() < 0.03);
            let broke = seen(&ev, 0, "bf_up_break")
                .into_iter()
                .any(|e| e.t > up.t && e.t < up.t + flight::END * beat);
            assert!(crash.is_some() || broke, "{who}: it went up and never came down");
            let (from, to) = (up.t + flight::LIFT * beat, up.t + flight::CRASH * beat);
            let hurt = ev
                .iter()
                .any(|e| e.kind == "hit" && e.fields[0] == Value::Int(1) && (from..to).contains(&e.t));
            assert!(broke || !hurt, "{who}: something on the floor hit it up in the air");
            if let Some(t) = ko {
                let into = (t - up.t) / beat;
                assert!(
                    !(0.5..flight::CRASH - 0.05).contains(&into),
                    "{who}: a knock-out in the air"
                );
            }
        }
    }
    assert!(ups >= 6, "only {ups} flights in six fights");
}

#[test]
fn one_drop_comes_once_below_the_line_and_leaves_a_new_canopy() {
    let mut came = 0;
    for (who, seed) in [
        ("TRUMPET", 1),
        ("TRUMPET", 2),
        ("CLARINET", 1),
        ("PIANO", 2),
        ("TUBA", 3),
        ("SNARE DRUM", 1),
    ] {
        let mut low = f64::INFINITY;
        let mut ended = false;
        let mut was = false;
        let ev = play(&pair(who), seed, 2, 60.0, |f| {
            let s = &f.brain.bflute[0];
            if s.storm.is_some() && !was {
                low = f.balls[0].hp;
                assert!(low < f.rules.low_hp, "{who}: at {low} HP");
            }
            if was && s.storm.is_none() && f.winner.is_none() {
                ended = true;
                assert!(!s.wet && !f.balls[0].held && !f.balls[1].held, "{who}");
            }
            was = s.storm.is_some();
        });
        let n = seen(&ev, 0, "bf_low").len();
        assert!(n <= 1, "{who}: {n} of them");
        came += n;
        if ended {
            assert_eq!(seen(&ev, 0, "bf_bloom").len(), 1, "{who}");
            // (it can pop in the very step it is over)
            let t = seen(&ev, 0, "bf_low_end")[0].t;
            if let Some(e) = seen(&ev, 0, "bf_pop").into_iter().find(|e| (t..t + 0.2).contains(&e.t)) {
                assert_eq!(num(e, 8) as i64, PANELS, "{who}: the new canopy has every panel loaded");
            }
        }
    }
    assert!(came >= 3, "it came in {came} of six fights");
}

/// Against everybody, from either side: nobody leaves the ring, its specials go one at a time, what it holds it lets go
/// (whatever drives the other fighter), and every fight goes on: neither stays held.
#[test]
fn against_everybody_nobody_leaves_the_ring_or_is_left_held() {
    for o in everyone() {
        if o.name == NAME {
            continue;
        }
        let [me, foe] = pair(&o.name);
        for (k, p) in [(0, [me.clone(), foe.clone()]), (1, [foe, me])] {
            let who = &o.name;
            let mut since = [None::<f64>; 2];
            let mut end = (0.0, false, false);
            play(&p, 5 + k as u64, 2, 60.0, |f| {
                let s = &f.brain.bflute[k];
                let many = [s.cloud.is_some(), s.flight.is_some(), s.storm.is_some()];
                assert!(many.iter().filter(|x| **x).count() <= 1, "{who}: two specials at once");
                let lim = f.rules.a + 0.05;
                for (i, since) in since.iter_mut().enumerate() {
                    let b = &f.balls[i];
                    // (what a move of the enemy's does to either of them is not ours to judge)
                    if s.pull.is_some() || (i == k && s.zip.is_some()) || (s.cloud.is_none() && busy(f, k) && b.held) {
                        assert!(
                            b.p[0].abs() < lim && b.p[1].abs() < lim,
                            "{who}: {i} (the flute is {k}) at {:?}, {:.2} s",
                            b.p,
                            f.t
                        );
                    }
                    assert!(b.p[0].is_finite() && b.v[0].is_finite(), "{who}");
                    *since = match (b.held, *since) {
                        (true, None) => Some(f.t),
                        (true, s) => s,
                        _ => None,
                    };
                    if let Some(t) = *since {
                        // (the enemy can hold itself, or it, right after)
                        assert!(f.t - t < 40.0 * f.rules.beat, "{who}: {i} is held for ever");
                    }
                }
                let s = &f.brain.bflute[k];
                end = (
                    f.t,
                    f.winner.is_some(),
                    s.pull.is_some() || s.zip.is_some() || busy(f, k),
                );
            });
            assert!(
                !(end.1 && end.2),
                "{who}: it still holds something when the fight is over"
            );
        }
    }
}

/// A fight without the rework's ground rules fires a special whatever the moment: it waits for its bar.
#[test]
fn in_a_classic_fight_its_specials_still_come_on_the_one() {
    let (mut t0, mut beat) = (0.0, 0.0);
    let ev = play(&pair("TROMBONE"), 1, 0, 60.0, |f| {
        (t0, beat) = (f.rules.t_fight, f.rules.beat)
    });
    let mut n = 0;
    for kind in ["bf_cloud", "bf_up", "bf_low"] {
        for e in seen(&ev, 0, kind) {
            n += 1;
            let m = into_bar(t0, beat, e);
            assert!(m.abs() < 0.03, "{kind} at beat {m}");
        }
    }
    assert!(n >= 1, "no special at all in a Classic fight");
}
