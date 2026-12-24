//! The second edition of the fight rework's ground rules (`rework = 2`, what a new fight is fought under) is the first
//! without its faults. Each test here says what must hold in every fight under it, and that the first edition, which
//! the fights made under it keep, still has the fault (else the test would not see it).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use bf_core::event::{Event, Value};
use bf_core::recording::{Array, Recording};
use bf_sim::brain::starter::latest_form;
use bf_sim::roster::{FighterCfg, parse_roster};
use bf_sim::schedule::Schedule;
use bf_sim::{Fight, Rules, Setup, run};

/// The fighters a new fight is offered.
fn roster() -> Vec<FighterCfg> {
    let mut all = parse_roster(include_str!("../../bf-content/data/roster.json")).expect("the roster loads");
    all.extend(parse_roster(include_str!("../../bf-content/data/roster_new.json")).expect("the new roster loads"));
    // the retired fighters are never offered
    all.retain(|f| f.name != "GUITAR" && f.name != "SAX");
    all
}

/// A new fight of `pair` under edition `n`: each fighter in its newest form, hits that make it last.
fn setup<'a>(n: i64, pair: [&'a FighterCfg; 2], bpm: f64, seed: u64) -> Setup<'a> {
    let forms = pair.map(|f| latest_form(&f.name));
    in_forms(n, pair, forms, bpm, seed)
}

/// [`setup`] with the fighters in the forms `forms`: for a fight found by its seed, which a newer form would change.
fn in_forms<'a>(n: i64, pair: [&'a FighterCfg; 2], forms: [i64; 2], bpm: f64, seed: u64) -> Setup<'a> {
    let mut rules = Rules::new(bpm, 3.5);
    let forms = forms.map(Value::Int);
    let rework = BTreeMap::from([
        ("rework".to_string(), Value::Int(n)),
        ("forms".to_string(), Value::List(forms.to_vec())),
        ("dmg_scale".to_string(), Value::Float(0.45)),
    ]);
    rules.apply(&rework).expect("the rework's rules");
    Setup {
        fighters: pair,
        rules,
        seed,
    }
}

/// The same fight with fighter `k` in its form `n`.
fn in_form<'a>(s: &Setup<'a>, k: usize, n: i64) -> Setup<'a> {
    let mut forms = s.fighters.map(|f| Value::Int(latest_form(&f.name)));
    forms[k] = Value::Int(n);
    let mut rules = s.rules.clone();
    let forms = BTreeMap::from([("forms".to_string(), Value::List(forms.to_vec()))]);
    rules.apply(&forms).expect("the forms");
    Setup {
        fighters: s.fighters,
        rules,
        seed: s.seed,
    }
}

/// Every fighter of `names` against every other fighter of the roster, in either corner, under edition `n`: what
/// `each` says of a fight, put together.
fn against_all<T: Send>(n: i64, names: &[&str], seeds: u64, each: impl Fn(&Setup, usize) -> Vec<T> + Sync) -> Vec<T> {
    let all = roster();
    let jobs: Vec<(usize, usize, u64)> = (0..all.len())
        .filter(|&a| names.contains(&all[a].name.as_str()))
        .flat_map(|a| (0..all.len()).map(move |b| (a, b)))
        .filter(|(a, b)| a != b)
        .flat_map(|(a, b)| (1..=seeds).map(move |s| (a, b, s)))
        .collect();
    let next = AtomicUsize::new(0);
    let said = Mutex::new(Vec::new());
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                while let Some(&(a, b, seed)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let bpm = [120.0, 100.0, 150.0, 132.0][(seed as usize + a + b) % 4];
                    // the fighter asked about stands left in one fight and right in the next
                    let k = (a + b + seed as usize) % 2;
                    let pair = if k == 0 { [&all[a], &all[b]] } else { [&all[b], &all[a]] };
                    let found = each(&setup(n, pair, bpm, seed), k);
                    said.lock().unwrap_or_else(|e| e.into_inner()).extend(found);
                }
            });
        }
    });
    said.into_inner().unwrap_or_else(|e| e.into_inner())
}

fn named(s: &Setup) -> String {
    format!(
        "{} v {} seed {} at {} bpm",
        s.fighters[0].name, s.fighters[1].name, s.seed, s.rules.bpm
    )
}

/// What a special sends when it starts, for every fighter that cannot start one while another of its own is under way:
/// the fighter, the ability's kind, the event.
const STARTS: [(&str, &str, &str); 20] = [
    ("FLUTE", "haste", "blowpipe"),
    ("FLUTE", "dance", "dance"),
    ("FLUTE", "wave", "king"),
    ("HORN", "shield", "backdraft"),
    ("HORN", "haste", "burner"),
    ("HORN", "flick", "flash"),
    ("VIOLIN", "arc", "vl_sling_wind"),
    ("VIOLIN", "haste", "vl_trem"),
    ("VIOLIN", "wave", "vl_lap"),
    ("PICCOLO", "haste", "pb_flock"),
    ("PICCOLO", "over_band", "pec_canon"),
    ("PICCOLO", "shatter", "pgf_glass"),
    ("BASS GUITAR", "fret_slide", "fret_slide"),
    ("BASS GUITAR", "slingshot", "slingshot"),
    ("TENOR SAX", "runway", "tn_kids"),
    ("TENOR SAX", "subtone", "tn_bread"),
    ("TENOR SAX", "stagedive", "tn_mine"),
    ("FLUGELHORN", "flank", "fha_start"),
    ("FLUGELHORN", "arc", "fhb_start"),
    ("FLUGELHORN", "take_wing", "fhc_start"),
];

/// The specials of fighter `k` that were announced and did nothing.
fn dropped(rec: &Recording, k: usize) -> Vec<String> {
    let name = rec.names[k].as_str();
    let start = |e: &Event| STARTS.iter().find(|s| s.0 == name && s.1 == e.s(4)).map(|s| s.2);
    let mine: Vec<&Event> = rec.events.iter().filter(|e| e.who() == Some(k)).collect();
    let end = rec.t_ko.unwrap_or(rec.events.last().map_or(0.0, |e| e.t));
    let beat = 60.0
        / rec.rules.get("bpm").map_or(120.0, |b| match b {
            Value::Float(x) => *x,
            _ => 120.0,
        });
    let mut out = Vec::new();
    for (i, e) in mine.iter().enumerate() {
        let Some(starts) = (e.kind == "ability").then(|| start(e)).flatten() else {
            continue;
        };
        // it starts before the next one is announced; a VIOLIN finishes its stroke first, so its last may be cut off
        let after = mine[i + 1..]
            .iter()
            .take_while(|n| n.kind != "ability" || start(n).is_none());
        let cut = name == "VIOLIN" && end - e.t < 4.0 * beat;
        if !after.into_iter().any(|n| n.kind == starts) && !cut {
            out.push(format!("{} at {:.2}", e.s(3), e.t));
        }
    }
    out
}

/// A special whose time comes while another of its fighter's is still under way waits for a later beat. Under the first
/// edition it was announced on the screen, used up, and did nothing: three in ten of the FLUTE's, HORN's and VIOLIN's.
#[test]
fn a_special_waits_for_the_one_before_it() {
    let names: BTreeSet<&str> = STARTS.iter().map(|s| s.0).collect();
    let names: Vec<&str> = names.into_iter().collect();
    let of = |n: i64| {
        against_all(n, &names, 2, |s, k| {
            let rec = run(s, true).expect("the fight runs");
            let what = dropped(&rec, k);
            what.into_iter().map(|w| format!("{}: {w}", named(s))).collect()
        })
    };
    let second = of(2);
    assert!(
        second.is_empty(),
        "{}: {:?}",
        second.len(),
        &second[..second.len().min(5)]
    );
    let first = of(1);
    for name in names {
        assert!(
            first.iter().any(|w| w.contains(name)),
            "{name} never dropped one under the first edition"
        );
    }
}

/// A ring hits an enemy its edge passes, whichever of the two moves toward the other. Under the first edition it only
/// hit one that its edge passed between two steps by its own speed, and an enemy running in slipped through: one ring
/// in eight.
#[test]
fn no_enemy_slips_through_a_ring() {
    let names = [
        "BAGPIPES",
        "OBOE",
        "HARP",
        "SYNTH",
        "TROMBONE",
        "BASS DRUM",
        "CONTRABASS",
    ];
    let of = |n: i64| {
        against_all(n, &names, 1, |s, k| {
            let mut f = Fight::new(s, false).expect("the fight starts");
            let mut sched = Schedule::new(&mut f);
            // by ring: for how many steps the enemy was inside its edge, and whether it was hit
            let mut inside: BTreeMap<String, (u32, bool)> = BTreeMap::new();
            while f.t < 61.0 && f.balls.iter().all(|b| b.hp > 0.0) {
                sched.step(&mut f);
                for w in f.waves.iter().filter(|w| w.owner == k) {
                    let o = f.balls[1 - k].p;
                    let dist = ((o[0] - w.c[0]).powi(2) + (o[1] - w.c[1]).powi(2)).sqrt();
                    let ring = inside
                        .entry(format!("{} at {:.2} from {:.3?}", w.name, w.t0, w.c))
                        .or_default();
                    ring.0 += u32::from(dist - 0.5 * f.rules.r < w.r - 0.05);
                    ring.1 |= w.hit;
                }
            }
            // (an enemy that ran in on the ring's last step is let off)
            let slipped = inside.into_iter().filter(|(_, (steps, hit))| *steps > 1 && !hit);
            slipped.map(|(w, _)| format!("{}: {w}", named(s))).collect()
        })
    };
    let second = of(2);
    assert!(
        second.is_empty(),
        "{}: {:?}",
        second.len(),
        &second[..second.len().min(5)]
    );
    assert!(of(1).len() > 100, "the first edition let none through");
}

/// How long at most fighter `o` is held in one spot with the other right beside it: it stays within a third of a unit
/// of where it was, and next to a rope, if `roped`. In seconds.
fn held(s: &Setup, o: usize, roped: bool) -> f64 {
    held_while(s, o, |f| {
        let p = f.balls[o].p;
        let lim = f.rules.a - f.balls[o].rad.unwrap_or(f.rules.r) - 0.35;
        !roped || p[0].abs() > lim || p[1].abs() > lim
    })
}

/// The same, of the steps `counts` lets count.
fn held_while(s: &Setup, o: usize, counts: impl Fn(&Fight) -> bool) -> f64 {
    let mut f = Fight::new(s, false).expect("the fight starts");
    let mut sched = Schedule::new(&mut f);
    let (mut spot, mut since, mut most) = (f.balls[o].p, f.t, 0.0f64);
    let gap = |p: [f64; 2], q: [f64; 2]| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt();
    while f.t < 61.0 && f.balls.iter().all(|b| b.hp > 0.0) {
        sched.step(&mut f);
        let p = f.balls[o].p;
        if counts(&f) && gap(p, f.balls[1 - o].p) < 1.7 && gap(p, spot) < 0.35 {
            most = most.max(f.t - since);
        } else {
            (spot, since) = (p, f.t);
        }
    }
    most
}

/// The longest first.
fn longest(mut all: Vec<(f64, String)>) -> Vec<(f64, String)> {
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all
}

/// A walking bass that has its enemy against the ropes walks back after a bar, and comes again. Under the first edition
/// it stamped on the spot until the K.O.: a HARP, a CONTRABASSOON or a BASS SAX stood there for ten to twenty seconds.
#[test]
fn a_walking_bass_gives_its_enemy_room() {
    let of = |n: i64| {
        longest(against_all(n, &["CONTRABASS"], 2, |s, k| {
            vec![(held(s, 1 - k, true), named(s))]
        }))
    };
    let second = of(2);
    assert!(second[0].0 < 4.0, "{:?}", &second[..5]);
    let first = of(1);
    assert!(first[0].0 > 10.0, "the first edition never did: {:?}", first[0]);
}

/// A CONTRABASSOON keeps its footing when it bounces off its own pipes. Under the first edition a bounce took its
/// footwork away for a moment: between a pipe and its enemy the bounces never end, and it stood there for seconds. The
/// pipes are its first form's. Its second form, the plumber, has none, and does not stand there for seconds either. (What it
/// does while somebody carries it is that one's affair: a PIANO has it under its lid for seven beats.)
#[test]
fn a_contrabassoon_gets_away_from_its_own_pipes() {
    let of = |n: i64, form: i64| {
        longest(against_all(n, &["CONTRABASSOON"], 2, |s, k| {
            vec![(held_while(&in_form(s, k, form), k, |f| !f.balls[k].carried), named(s))]
        }))
    };
    for form in [1, 2] {
        let second = of(2, form);
        assert!(second[0].0 < 3.0, "form {form}: {:?}", &second[..5]);
    }
    let first = of(1, 1);
    assert!(first[0].0 > 5.0, "the first edition never did: {:?}", first[0]);
}

/// A CONTRABASS CLARINET's tug (its second form steers itself: the engine never walks it) keeps moving, and so does whoever
/// it shoves about.
#[test]
fn a_tugboat_does_not_lie_at_anchor() {
    let all = longest(against_all(2, &["CONTRABASS CLARINET"], 2, |s, k| {
        [k, 1 - k].map(|i| (held(s, i, false), named(s))).to_vec()
    }));
    assert!(all[0].0 < 4.0, "{:?}", &all[..5]);
}

/// A TUBA in the air over its enemy (SUBSONIC) or winded after it does not charge too. Under the first edition an
/// OOMPAH still running went on charging from up there, and knocked the enemy away from under the flop: in nearly every
/// second one.
#[test]
fn a_tuba_does_not_charge_from_the_air() {
    let of = |n: i64| {
        against_all(n, &["TUBA"], 3, |s, k| {
            let rec = run(s, true).expect("the fight runs");
            let (mut up, mut winded) = (false, f64::NEG_INFINITY);
            let mut charged = Vec::new();
            for e in rec.events.iter().filter(|e| e.who() == Some(k)) {
                match e.kind.as_str() {
                    "fx_hop" => up = true,
                    "flop" => (up, winded) = (false, e.t + 1.9 * 60.0 / s.rules.bpm),
                    "dash" if up || e.t < winded => charged.push(format!("{}: {:.2}", named(s), e.t)),
                    "hit" if up && e.s(7) == "ram" => charged.push(format!("{}: a hit at {:.2}", named(s), e.t)),
                    _ => {}
                }
            }
            charged
        })
    };
    let second = of(2);
    assert!(
        second.is_empty(),
        "{}: {:?}",
        second.len(),
        &second[..second.len().min(5)]
    );
    assert!(of(1).iter().any(|w| w.contains("a hit")), "the first edition never did");
}

/// How long at most fighter `o`'s centre is outside the ropes (they are at 3.0), in frames, and how far out it gets. The
/// time a CONTRA-ALTO CLARINET's shredder has it, which is outside them, does not count.
fn outside(s: &Setup, o: usize) -> (usize, f64) {
    let rec = run(s, true).expect("the fight runs");
    let Array::F64 { data, .. } = &rec.arrays["P"] else {
        panic!("positions are floats");
    };
    let shredded = shredded(&rec, 1 - o);
    let (mut now, mut most, mut furthest) = (0, 0, 0.0f64);
    for (i, at) in data.as_chunks::<4>().0.iter().enumerate() {
        let t = (i + rec.f0) as f64 / f64::from(rec.fps);
        if shredded.iter().any(|(from, to)| (*from..=*to).contains(&t)) {
            now = 0;
            continue;
        }
        let out = at[2 * o].abs().max(at[2 * o + 1].abs());
        now = if out > 3.0 { now + 1 } else { 0 };
        most = most.max(now);
        furthest = furthest.max(out);
    }
    (most, furthest)
}

/// When fighter `k`'s shredder has the enemy: from the teeth's edge to where it lands back in the ring, or to the end of
/// a shredder that something stopped.
fn shredded(rec: &Recording, k: usize) -> Vec<(f64, f64)> {
    let mut spans = Vec::new();
    let mut from = None;
    for e in rec.events.iter().filter(|e| e.who() == Some(k)) {
        match e.kind.as_str() {
            "cp_lip" => from = Some(e.t),
            "cp_slap" | "cp_end" => spans.extend(from.take().map(|from| (from, e.t))),
            _ => {}
        }
    }
    spans
}

/// A fighter that cannot move away (a BASS SAX planted for its TILT; whoever an OPHICLEIDE's CONSTRICT caught mid-hop
/// or at anchor) is not pressed out through the ropes by the one that another step drives into it: a walking, marching
/// or rolling enemy, the serpent's head running round it. Under the first edition it went out step by step, up to 4.8
/// from the middle, and stayed there.
#[test]
fn a_fighter_that_cannot_move_is_not_pressed_out_through_the_ropes() {
    let said = |s: &Setup, o: usize| {
        let (frames, furthest) = outside(s, o);
        // a slide or a throw may carry it over the ropes for a moment
        (frames > 30).then(|| format!("{}: {frames} frames, {furthest:.1} from the middle", named(s)))
    };
    let planted = |n: i64| against_all(n, &["BASS SAX"], 12, |s, k| said(s, k).into_iter().collect());
    // the serpent does it once in some 3,000 fights, these two found with everyone in their first form
    let all = roster();
    let fighter = |name: &str| all.iter().find(|f| f.name == name).expect("a fighter");
    let bound = |n: i64| {
        [("BASSOON", 100.0, 39), ("TIMPANI", 132.0, 101)]
            .into_iter()
            .filter_map(|(held, bpm, seed)| {
                let pair = [fighter(held), fighter("OPHICLEIDE")];
                said(&in_forms(n, pair, [1, 1], bpm, seed), 0)
            })
            .collect::<Vec<String>>()
    };
    assert_eq!((planted(2), bound(2)), (vec![], vec![]));
    let first = (planted(1).len(), bound(1).len());
    assert!(first.0 > 2 && first.1 == 2, "the first edition never did: {first:?}");
}
