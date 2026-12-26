//! Fights for the Flugelhorn's second form, the moth: its bars, its ladder, its three specials, and that nobody jumps.
use std::collections::BTreeMap;

use bf_core::event::Event;

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// FLUGELHORN and an opponent from the rosters.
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

/// Steps a fight of the moth (left) against the newest form of `other` for `secs`, hands it to `look` after every step, and gives
/// its events and the length of a beat.
fn play(other: &str, seed: u64, secs: f64, mut look: impl FnMut(&mut Fight)) -> (Vec<Event>, f64) {
    let p = pair(other);
    let mut setup = testing::bare_setup(&p, seed);
    let forms = Value::List(vec![
        Value::Int(FORM),
        Value::Int(crate::brain::starter::latest_form(other)),
    ]);
    setup
        .rules
        .apply(&BTreeMap::from([
            ("rework".to_string(), Value::Int(2)),
            ("forms".to_string(), forms),
        ]))
        .expect("rules");
    let setup: Setup<'_> = setup;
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

/// The fighters a new attack is hardest on: they hit all the time, hop, hide, stand still, or keep away.
const MANY: [(&str, u64); 8] = [
    ("DRUMS", 2),
    ("CLARINET", 3),
    ("BASSOON", 5),
    ("HARP", 1),
    ("VIOLIN", 4),
    ("TIMPANI", 6),
    ("HORN", 7),
    ("GLOCKENSPIEL", 8),
];

/// What a fight looks like, for whoever tunes it: `cargo test -p bf-sim flugel::tests::shown -- --ignored --nocapture`.
#[test]
#[ignore = "a report"]
fn shown() {
    for (other, seed) in MANY {
        let (mut idle_s, mut run, mut longest, mut at, mut held, mut n_steps) = (0.0, 0.0, 0.0_f64, 0.0, 0.0, 0.0);
        let mut was: Option<[V2; 2]> = None;
        let mut far = [(0.0, 0.0, 0); 2];
        let (events, beat) = play(other, seed, 40.0, |f| {
            if f.t < f.rules.t_fight || f.winner.is_some() {
                return;
            }
            n_steps += 1.0;
            if idle(&f.brain.flugel[0]) {
                idle_s += 1.0;
                run += f.rules.dt / f.rules.beat;
                if run > 3.0 && (run * 2.0).fract() < 0.01 && std::env::var("WHY").is_ok() {
                    let (b, s) = (&f.balls[0], &f.brain.flugel[0]);
                    println!(
                        "      {:.2} s: bar {:?} due {} lost {} stunned {} boost {:.2} gripped {} grabbed {} free at {:.2} ready {:?} owed {} n {} foe held {} grabbed {} pinned {} smashed {} shadow {} swan {} strut {} dive {} rew {} carried {}",
                        f.t,
                        in_bar(f, 0),
                        due(f, 0),
                        lost(f, 0),
                        stunned(f, 0),
                        b.boost,
                        gripped(f, 1),
                        f.balls[1].grabbed,
                        s.t_free,
                        b.ready,
                        s.owed,
                        s.n,
                        f.balls[1].held,
                        f.balls[1].grabbed,
                        f.balls[1].pinned,
                        f.balls[1].smashed,
                        f.balls[1].shadow,
                        f.balls[1].swan.is_some(),
                        f.balls[1].strut.is_some(),
                        f.balls[1].dive.is_some(),
                        rewinding(f, 1),
                        b.carried,
                    );
                }
                if run > longest {
                    longest = run;
                    at = f.t;
                }
            } else {
                run = 0.0;
            }
            if f.brain.flugel[0].foe.is_some() {
                held += 1.0;
            }
            let now = [f.balls[0].p, f.balls[1].p];
            if let Some(w) = was {
                for i in 0..2 {
                    let d = geom::norm(geom::sub(now[i], w[i]));
                    if d > 0.3 && std::env::var("WHY").is_ok() {
                        println!(
                            "      {:.3} s: ball {i} steps {d:.2} while {}",
                            f.t,
                            doing(&f.brain.flugel[0])
                        );
                    }
                    if d > far[i].0 {
                        far[i] = (d, f.t, doing(&f.brain.flugel[0]));
                    }
                }
            }
            was = Some(now);
        });
        println!(
            "    idle {:.0}% (longest {longest:.1} beats at {at:.1} s), the enemy in hand {:.0}%, biggest steps {far:.3?}",
            100.0 * idle_s / n_steps,
            100.0 * held / n_steps
        );
        let n = |k: &str| of(&events, k).len();
        println!(
            "{other}: clicks {} bonks {} hugs {} pops {} claps {} misses {} posts {} loose {} off {} | thread {} ping {} glow {} bzzt {} moon {}",
            n("fh_click"),
            n("fh_bonk"),
            n("fh_hug"),
            n("fh_pop"),
            n("fh_clap"),
            n("fh_miss"),
            n("fh_post"),
            n("fh_loose"),
            n("fh_off"),
            n("fha_start"),
            n("fha_ping"),
            n("fhb_start"),
            n("fhb_bzzt"),
            n("fhc_start"),
        );
        let first = of(&events, "fh_click")[0].t;
        for e in events
            .iter()
            .filter(|e| (e.kind.starts_with("fh") && e.kind != "fh_pose") || e.kind == "hit" || e.kind == "ability")
        {
            if (e.t - first) / beat < 40.0 && std::env::var("SHOW").is_ok_and(|w| w == other) {
                println!("  {:6.2} {:10} {:?}", (e.t - first) / beat, e.kind, e.fields);
            }
        }
    }
}

/// A fight of the moth in `form` against `other`, with stage directions of the workbench, for `beats` beats.
fn staged(other: &str, seed: u64, form: i64, lab: &[&str], beats: f64) -> (Vec<Event>, f64) {
    let p = pair(other);
    let mut setup = testing::bare_setup(&p, seed);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(2))]))
        .expect("rules");
    setup.rules.forms = Some([form, crate::brain::starter::latest_form(other)]);
    setup.rules.lab = lab.iter().map(ToString::to_string).collect();
    let mut f = testing::fight(&setup, false);
    let mut sched = Schedule::new(&mut f);
    let beat = f.rules.beat;
    let end = f.rules.t_fight + beats * beat;
    while f.t < end && f.winner.is_none() {
        sched.step(&mut f);
    }
    (f.events.clone(), beat)
}

fn first(events: &[Event], kind: &str) -> f64 {
    of(events, kind)
        .first()
        .map(|e| e.t)
        .unwrap_or_else(|| panic!("no {kind}"))
}

#[test]
fn only_a_flugelhorn_in_form_2_is_the_moth() {
    assert_eq!(crate::brain::starter::latest_form(NAME), FORM);
    let (events, _) = staged("TARGET DUMMY", 1, FORM, &[], 20.0);
    assert!(events.iter().any(|e| e.kind == "fh_bonk"));
    assert!(!events.iter().any(|e| e.kind == "wing_clap"));
    // form 1 fights as before: nothing of the moth's happens in it
    let (events, _) = staged("TARGET DUMMY", 1, 1, &[], 40.0);
    assert!(!events.iter().any(|e| e.kind.starts_with("fh")));
}

#[test]
fn a_light_a_bar_and_its_head_is_there_on_the_fourth_beat() {
    let (events, beat) = staged("TARGET DUMMY", 1, FORM, &[], 40.0);
    let bonks = of(&events, "fh_bonk");
    assert!(bonks.len() >= 3, "{} bonks", bonks.len());
    // amber, yellow, white
    let rungs: Vec<i64> = of(&events, "fh_click")
        .iter()
        .filter(|e| e.i(8) != 3)
        .map(|e| e.i(3))
        .collect();
    assert_eq!(rungs[..3], [1, 2, 3]);
    for e in of(&events, "fh_click").iter().filter(|e| e.i(8) != 3) {
        // (after a special it can be half a beat shorter)
        let long = (e.f(5) - e.f(4)) / beat;
        assert!(
            (long - 3.0).abs() < 0.06 || (long - 2.5).abs() < 0.06,
            "it takes {long}"
        );
    }
    // the white one is held until it pops, then it is dark, then there is a clap
    let (hug, pop) = (first(&events, "fh_hug"), first(&events, "fh_pop"));
    let (dark, clap) = (first(&events, "fh_dark"), first(&events, "fh_clap"));
    assert!(hug < pop && pop < dark && dark < clap && clap - hug < 5.0 * beat);
}

#[test]
fn a_whole_jumper_comes_off() {
    let (events, beat) = staged("BASSOON", 2, FORM, &["@1:6"], 34.0);
    let t0 = first(&events, "fha_start");
    let near = |kind: &str, x: f64| {
        let b = (first(&events, kind) - t0) / beat;
        assert!((b - x).abs() < 0.12, "{kind} comes on beat {b}");
    };
    near("fha_on", 1.0);
    near("fha_thread", 2.0);
    near("fha_ping", 6.0);
    assert_eq!(of(&events, "fha_row").len(), 12);
    assert!(of(&events, "fha_sleeve").len() >= 3);
    assert_eq!(of(&events, "fha_end").len(), 1);
}

#[test]
fn a_butterfly_flies_into_a_lamp() {
    let (events, _) = staged("BASSOON", 2, FORM, &["@2:6"], 36.0);
    let kinds = [
        "fhb_start",
        "fhb_cocoon",
        "fhb_hatch",
        "fhb_lamp",
        "fhb_bzzt",
        "fhb_thud",
        "fhb_too",
        "fhb_end",
    ];
    for w in kinds.windows(2) {
        assert!(first(&events, w[0]) < first(&events, w[1]), "{} before {}", w[0], w[1]);
    }
}

#[test]
fn the_moon_is_a_lamp_and_comes_down_once() {
    let (events, beat) = staged("BASSOON", 4, FORM, &["@low:8"], 60.0);
    let t0 = first(&events, "fhc_start");
    assert_eq!(of(&events, "fhc_start").len(), 1);
    assert_eq!(of(&events, "fhc_slab").len(), 3);
    assert!(((first(&events, "fhc_clap") - t0) / beat - 11.0).abs() < 0.1);
    assert!(((first(&events, "fhc_crash") - t0) / beat - 14.0).abs() < 0.1);
    assert_eq!(of(&events, "fhc_end").len(), 1);
}

/// Nobody is moved in one step to where they cannot have got to: a leap on the picture.
#[test]
fn nobody_jumps_and_the_enemy_has_most_of_the_fight() {
    for (other, seed) in MANY {
        let mut was: Option<[V2; 2]> = None;
        let mut gone = false;
        let (mut far, mut held, mut n) = ([(0.0_f64, 0.0); 2], 0.0, 0.0);
        play(other, seed, 34.0, |f| {
            if f.t < f.rules.t_fight || f.winner.is_some() {
                return;
            }
            n += 1.0;
            // (a ball that was hit flies: that is not held)
            let s = &f.brain.flugel[0];
            held += f64::from(u8::from(s.foe.is_some() && s.does != 3));
            let now = [f.balls[0].p, f.balls[1].p];
            // (while it sits on the moon nobody sees where it is)
            let away = f.brain.flugel[0].gone;
            if let Some(w) = was {
                for i in 0..2 {
                    let d = geom::norm(geom::sub(now[i], w[i]));
                    if d > far[i].0 && !(i == 0 && (away || gone)) {
                        far[i] = (d, f.t);
                    }
                }
            }
            (was, gone) = (Some(now), away);
        });
        assert!(
            far[0].0 < 0.45,
            "{other}: the moth steps {:.2} at {:.2} s",
            far[0].0,
            far[0].1
        );
        assert!(held / n < 0.42, "{other} is held {:.0}% of the fight", 100.0 * held / n);
    }
}
