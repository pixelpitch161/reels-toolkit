//! Scripted fights for the GLOCKENSPIEL: the ricochet's plans (bars inside the ropes, legs clear of the enemy, mirror-true), its
//! tings and hits on their beats, the stings, and each special from start to end.

use std::collections::BTreeMap;

use bf_core::event::{Event, Value};

use super::*;
use crate::fight::Setup;
use crate::roster::{FighterCfg, parse_roster};
use crate::schedule::Schedule;
use crate::testing;

/// The Glockenspiel and an opponent from the rosters.
fn pair(other: &str) -> [FighterCfg; 2] {
    let mut all = parse_roster(include_str!("../../../../bf-content/data/roster.json")).expect("the roster loads");
    for more in [
        include_str!("../../../../bf-content/data/roster_new.json"),
        include_str!("../../../../bf-content/data/roster_dev.json"),
    ] {
        all.extend(parse_roster(more).expect("the roster loads"));
    }
    let find = |name: &str| {
        all.iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("{name} is not in the rosters"))
            .clone()
    };
    [find(NAME), find(other)]
}

/// A rework fight with the Glockenspiel on the left.
fn rework<'a>(pair: &'a [FighterCfg; 2], seed: u64) -> Setup<'a> {
    let mut setup = testing::bare_setup(pair, seed);
    setup
        .rules
        .apply(&BTreeMap::from([("rework".to_string(), Value::Int(2))]))
        .unwrap();
    setup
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

fn num(e: &Event, i: usize) -> f64 {
    match e.fields[i] {
        Value::Float(x) => x,
        Value::Int(n) => n as f64,
        _ => panic!("field {i} of {} is no number", e.kind),
    }
}

/// Every plan, from many spots, for every number of tings: the bars lie inside the ropes and off each other, every leg but the
/// last keeps off the enemy, and each bar is the mirror of its two legs. Nearly every spot has a plan.
#[test]
fn plans_fit_the_ring_and_are_mirror_true() {
    let a = 3.0;
    let (mut tried, mut found) = ([0; 5], [0; 5]);
    for n in 1..=4 {
        for i in 0..14 {
            for j in 0..14 {
                let g = |n: i32| -2.3 + 4.6 * f64::from(n) / 13.0;
                let me = [g(i), g((i * 5 + j * 3) % 14)];
                let foe = [g(j), g((j * 5 + i * 7 + 2) % 14)];
                if geom::norm(geom::sub(me, foe)) < 1.6 {
                    continue;
                }
                tried[n] += 1;
                let fit = Fit {
                    me,
                    foe,
                    foes: [foe; 5],
                    a,
                    bars: &[],
                    kind: Kind::Front,
                    loose: false,
                    side: 1.0,
                    shift: [(g(i) + g(j)) / 9.2, (g(i) - g(j)) / 9.2],
                };
                let at = beats(n, false);
                let legs: Vec<f64> = (0..=n)
                    .map(|i| best_len(at.get(i).copied().unwrap_or(HIT) - if i == 0 { SHOT } else { at[i - 1] }))
                    .collect();
                let Some(p) = plan(&fit, n, &legs) else {
                    continue;
                };
                found[n] += 1;
                assert_eq!(p.n, n);
                for (i, &len) in LENGTHS.iter().enumerate().take(n) {
                    let from = if i == 0 { me } else { p.at[i - 1] };
                    let to = if i + 1 == n { foe } else { p.at[i + 1] };
                    let clear = 1.3_f64.min(0.89 * geom::norm(geom::sub(foe, from)));
                    assert!(off_line(foe, from, p.at[i]) > clear, "a leg runs through the enemy");
                    let (came, goes) = (unit(geom::sub(p.at[i], from)), unit(geom::sub(to, p.at[i])));
                    let m = p.m[i];
                    let back = geom::sub(came, geom::scale(m, 2.0 * geom::dot(came, m)));
                    assert!(geom::norm(geom::sub(back, goes)) < 1e-6, "bar {i} is no mirror");
                    let c = geom::add(p.at[i], geom::scale(m, OFF));
                    for s in [-0.5, 0.5] {
                        let e = geom::add(c, geom::scale(perp(m), s * len));
                        assert!(
                            e[0].abs() < a && e[1].abs() < a,
                            "a bar's end is outside the ropes: {e:?}"
                        );
                    }
                }
            }
        }
    }
    println!("plans found {found:?} of {tried:?}");
    assert!(found[2] * 10 > tried[2] * 9, "{found:?} of {tried:?}");
    assert!(found[1] * 2 > tried[1], "{found:?} of {tried:?}");
}

/// Against the dummy: phrase after phrase, every ting on its beat, most phrases hit, nobody but the Glockenspiel plays so.
#[test]
fn the_tings_ring_on_their_beats_and_the_phrases_hit() {
    let p = pair("TARGET DUMMY");
    let mut f = testing::fight(&rework(&p, 3), false);
    assert!(on(&f, 0) && !on(&f, 1));
    let mut sched = Schedule::new(&mut f);
    for _ in 0..20_000 {
        if f.winner.is_some() {
            break;
        }
        sched.step(&mut f);
    }
    let plans = seen(&f.events, "gr_plan");
    let tings = seen(&f.events, "gr_ting");
    let last: Vec<_> = seen(&f.events, "gr_hit")
        .into_iter()
        .filter(|e| num(e, 5) == 1.0)
        .collect();
    println!(
        "{} plans, {} tings, {} hits, {} misses, {} breaks, {} touches; ends {:.1} s",
        plans.len(),
        tings.len(),
        last.len(),
        seen(&f.events, "gr_miss").len(),
        seen(&f.events, "gr_break").len(),
        seen(&f.events, "gr_touch").len(),
        f.t - f.rules.t_fight,
    );
    assert!(plans.len() >= 6);
    assert!(last.len() * 2 >= plans.len());
    let beat = f.rules.beat;
    for e in &plans {
        let n = num(e, 7) as usize;
        for i in 0..n {
            let when = num(e, 8 + 7 * i + 6);
            let no = num(e, 8 + 7 * i);
            // the ting that belongs to it, if the phrase was not broken off
            if let Some(q) = tings
                .iter()
                .find(|q| num(q, 1) == no && (q.t - when).abs() < 0.6 * beat)
            {
                assert!((q.t - when).abs() < 0.02, "a ting off its beat by {}", q.t - when);
            }
        }
    }
}

/// Against fighters that step aside, crowd it and knock it about: a phrase that misses comes back off one more bar, on the half
/// beat it was announced for, and never more often than its level allows; it is never still for long.
#[test]
fn it_comes_back_off_one_more_bar() {
    let (mut again, mut back) = (0, 0);
    for foe in ["FLUTE", "CORNET", "PIANO", "TUBA"] {
        let p = pair(foe);
        let mut f = testing::fight(&rework(&p, 4), false);
        let mut sched = Schedule::new(&mut f);
        for _ in 0..4000 {
            sched.step(&mut f);
        }
        let mut row = 0;
        let mut waiting: Option<f64> = None;
        for e in f.events.iter().filter(|e| e.fields.first() == Some(&Value::Int(0))) {
            match e.kind.as_ref() {
                "gr_plan" => (row, waiting) = (0, None),
                "gr_again" => {
                    again += 1;
                    row += 1;
                    assert!(row <= 2, "it came back {row} times in one phrase");
                    waiting = Some(num(e, 7));
                }
                "gr_break" | "gr_drop" => waiting = None,
                "gr_ting" => {
                    if let Some(when) = waiting.take() {
                        assert!((e.t - when).abs() < 0.02, "off by {}", e.t - when);
                        back += 1;
                    }
                }
                _ => {}
            }
        }
    }
    println!("came back {again} times, {back} of them off the bar on its beat");
    assert!(again >= 8 && back * 2 > again);
}

/// Each special runs from its start to its end on its own beats and lets the enemy go.
#[test]
fn the_specials_run_to_their_ends() {
    for (kind, start, end, how, beats) in [
        ("MAGIC BELLS", "gm_start", "gm_end", "stamp", 8.0),
        ("JOUST", "gj_start", "gj_end", "strike", 8.0),
        ("RING THE BELL", "gh_start", "gh_end", "burst", 8.5),
    ] {
        let p = pair("TARGET DUMMY");
        let mut f = testing::fight(&rework(&p, 5), false);
        let mut sched = Schedule::new(&mut f);
        let abs = [&p[0].unlock1, &p[0].unlock2, &p[0].low];
        let ab = abs.into_iter().find(|a| a.name == kind).expect("the special");
        let mut n = 0;
        while n < 30 || taken(&f, 0, ab) {
            sched.step(&mut f);
            n += 1;
            assert!(n < 700, "{kind} never gets to start");
        }
        assert!(fire(&mut f, 0, ab));
        let mut steps = 0;
        while seen(&f.events, end).is_empty() {
            sched.step(&mut f);
            steps += 1;
            assert!(steps < 6000, "{kind} never ends");
        }
        let (a, b) = (seen(&f.events, start)[0].t, seen(&f.events, end)[0].t);
        assert!(
            ((b - a) / f.rules.beat - beats).abs() < 0.05,
            "{kind} lasts {}",
            (b - a) / f.rules.beat
        );
        assert!(hits(&f.events, how) > 0, "{kind} never hurts");
        assert!(!f.balls[1].held && !f.balls[0].air, "{kind} lets go");
        assert!(f.balls.iter().all(|b| b.p[0].abs() <= 2.45 && b.p[1].abs() <= 2.45));
        for _ in 0..1500 {
            sched.step(&mut f);
        }
        assert!(f.balls[1].stun <= 0.1 || special(&f, 0) || f.winner.is_some());
    }
}

/// Wherever the two stand, the dance leads to a rope, both dancers inside the ring and off each other.
#[test]
fn the_dance_fits_wherever_they_stand() {
    let lim = 3.0 - 0.6 - 0.02;
    for i in 0..10 {
        for j in 0..10 {
            let g = |n: i32| -lim + 2.0 * lim * f64::from(n) / 9.0;
            let foe = [g(i), g(j)];
            let me = [g((i * 3 + 4) % 10), g((j * 7 + 1) % 10)];
            let r = bells::layout(foe, me, lim);
            for q in r.foe.iter().chain(&r.partner[1..]) {
                assert!(q[0].abs() <= lim + 1e-9 && q[1].abs() <= lim + 1e-9, "{q:?} is outside");
            }
            for n in 1..6 {
                assert!(
                    geom::norm(geom::sub(r.foe[n], r.partner[n])) > 1.5,
                    "the partners collide"
                );
            }
            let e = r.foe[5];
            assert!(
                (e[0].abs().max(e[1].abs()) - lim).abs() < 1e-9,
                "the dance does not end on a rope"
            );
        }
    }
}

/// Against fighters that move the enemy's body themselves (a stroke, a zip, a swing, a leap): while a special has the enemy in
/// hand, that is where it is, and it starts no special of its own. Never more than [`BARS`] bars lie, and none across another.
#[test]
fn a_carried_enemy_stays_in_hand_and_the_bars_have_room() {
    let (mut carried, mut own) = (0, 0);
    for foe in [
        "VIOLIN",
        "SOPRILLO SAX",
        "HORN",
        "BARI SAX",
        "TUBA",
        "EUPHONIUM",
        "SUB-CONTRABASS SAX",
        "BASS FLUTE",
    ] {
        for seed in 1..4 {
            let p = pair(foe);
            let mut f = testing::fight(&rework(&p, seed), false);
            let mut sched = Schedule::new(&mut f);
            for _ in 0..5000 {
                if f.winner.is_some() {
                    break;
                }
                let was = holds(&f, 0);
                let seen = f.events.len();
                sched.step(&mut f);
                if was && holds(&f, 0) {
                    let fired = f.events[seen..]
                        .iter()
                        .any(|e| e.kind == "ability" && e.fields.first() == Some(&Value::Int(1)));
                    assert!(!fired, "{foe} fires a special in its hand");
                    if let Some(put) = f.brain.glock[0].put
                        && f.balls[1].held
                    {
                        carried += 1;
                        assert!(
                            geom::norm(geom::sub(f.balls[1].p, put)) < 1e-9,
                            "{foe} is not where the special has it"
                        );
                    }
                }
                own += f.events[seen..]
                    .iter()
                    .filter(|e| e.kind == "gm_break" || e.kind == "gj_break" || e.kind == "gh_break")
                    .count();
                let bars = &f.brain.glock[0].bars;
                assert!(bars.len() <= BARS, "{foe}, seed {seed}: {} bars lie", bars.len());
            }
        }
    }
    println!("{carried} steps in hand, {own} specials broken off");
    assert!(carried > 5000);
    assert!(own <= 2, "{own} specials broken off");
}

/// Enemies that never leave it alone (a hopper that stomps on every beat, one that leans on it, a big one that steps on it): it
/// digs in, shoves them, and its specials catch them, so it never stands helpless for long.
#[test]
fn nobody_keeps_it_from_acting() {
    let mut shoves = 0;
    for foe in ["BASSOON", "ELECTRIC", "CONTRABASS"] {
        let mut specials = 0;
        for seed in 1..=6 {
            let p = pair(foe);
            let mut setup = rework(&p, seed);
            setup.rules.dmg_scale = 0.45;
            let rec = crate::run(&setup, true).expect("the fight runs");
            let end = rec.t_ko.unwrap_or(60.0);
            let mut last = 3.5;
            let mut was = "";
            for e in rec.events.iter().take_while(|e| e.t <= end) {
                if e.fields.first() != Some(&Value::Int(0)) {
                    continue;
                }
                specials += usize::from(["gm_start", "gj_start", "gh_start"].contains(&e.kind.as_ref()));
                // a hit that comes of no flight: a shove
                shoves += usize::from(e.kind == "gr_hit" && was != "gr_fly" && was != "gr_ting" && was != "hit");
                if ["gr_hit", "gr_miss", "gr_ting"].contains(&e.kind.as_ref())
                    || e.kind.starts_with("gm_")
                    || e.kind.starts_with("gj_")
                    || e.kind.starts_with("gh_")
                {
                    assert!(
                        e.t - last < 7.0,
                        "{foe} seed {seed}: nothing from {last:.1} to {:.1}",
                        e.t
                    );
                    last = e.t;
                }
                if e.kind.starts_with("gr_") && e.kind != "gr_drop" && e.kind != "gr_sink" {
                    was = e.kind.as_ref();
                }
            }
        }
        assert!(specials >= 9, "{foe}: {specials} specials in six fights");
    }
    assert!(shoves > 0, "it never shoved anyone");
}

/// Two seeds of the same pair do not lay the same bars.
#[test]
fn no_two_fights_are_alike() {
    let first = |seed: u64| {
        let p = pair("PIANO");
        let mut f = testing::fight(&rework(&p, seed), false);
        let mut sched = Schedule::new(&mut f);
        while seen(&f.events, "gr_plan").is_empty() {
            sched.step(&mut f);
        }
        seen(&f.events, "gr_plan")[0].fields.clone()
    };
    let plans: Vec<_> = (1..=5).map(first).collect();
    for i in 0..plans.len() {
        for j in 0..i {
            assert_ne!(plans[i], plans[j], "seeds {} and {}", j + 1, i + 1);
        }
    }
}
