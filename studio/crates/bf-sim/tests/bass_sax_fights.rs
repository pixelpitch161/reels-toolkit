//! BASS SAX (a Studio fighter, no kit reference): its PAD BUMPERS, FLIPPERS, MULTIBALL and TILT fight several
//! fighters to the end from both corners without a panic or a number that is not one; its moves fire and land, the
//! per-frame `BUMPERS` rows are recorded, and a seed replays the same. The foes are picked for what they do to a
//! ball: TUBA swallows it, TIMPANI hops in the air, CELLO grabs, CONTRABASS walks, EUPHONIUM copies a kit move of
//! its own choosing (the bass sax's three moves are not on its list; `bumpers.rs` tests them fired without the pads
//! weapon), and a second BASS SAX lays its own pads. A lenient balance check: the bass sax wins some and loses
//! some (the Studio balances a pair by handicap and seed choice).

use bf_sim::roster::{FighterCfg, parse_roster};
use bf_sim::{Rules, Setup, run};

fn roster() -> Vec<FighterCfg> {
    let mut all = parse_roster(include_str!("../../bf-content/data/roster.json")).expect("the roster loads");
    all.extend(parse_roster(include_str!("../../bf-content/data/roster_new.json")).expect("the new roster loads"));
    all
}

const FOES: [&str; 8] = [
    "TUBA",
    "TIMPANI",
    "CELLO",
    "CONTRABASS",
    "EUPHONIUM",
    "VIOLIN",
    "SNARE DRUM",
    "BASS SAX",
];

#[test]
fn bass_sax_fights_to_the_end() {
    let all = roster();
    let of = |n: &str| {
        all.iter()
            .find(|f| f.name == n)
            .unwrap_or_else(|| panic!("{n} in the roster"))
    };
    let bs = of("BASS SAX");
    let (mut fights, mut kos, mut wins) = (0, 0, 0);
    let mut count = std::collections::BTreeMap::<&str, usize>::new();
    let mut hits = std::collections::BTreeMap::<String, usize>::new();
    let mut tilt_dmg = Vec::new();
    for foe in FOES {
        let foe = of(foe);
        let mut foe_wins = 0;
        let mut dealt = std::collections::BTreeMap::<String, f64>::new();
        let mut taken = 0.0;
        for seed in 1..=3u64 {
            for (side, fighters) in [(0usize, [bs, foe]), (1, [foe, bs])] {
                let setup = Setup {
                    fighters,
                    rules: Rules::new(120.0, 3.5),
                    seed,
                };
                let rec =
                    run(&setup, true).unwrap_or_else(|e| panic!("{} v {}: {e}", fighters[0].name, fighters[1].name));
                fights += 1;
                kos += usize::from(rec.t_ko.is_some());
                if rec.winner == Some(side) {
                    wins += 1;
                } else if rec.winner.is_some() {
                    foe_wins += 1;
                }
                assert!(rec.arrays.contains_key("BUMPERS"), "the fight records BUMPERS");
                let text = format!("{:?}", rec.events);
                assert!(
                    !text.contains("NaN") && !text.contains("(inf") && !text.contains("(-inf"),
                    "{} v {} seed {seed}: a number that is not one",
                    fighters[0].name,
                    fighters[1].name
                );
                let (mut starts, mut slams, mut in_tilt, mut dmg) = (0, 0, false, 0.0);
                let mut open_until: Option<f64> = None;
                for e in &rec.events {
                    if e.who() != Some(side) {
                        if e.kind == "hit" && foe.name != "BASS SAX" {
                            taken += e.f(4);
                        }
                        continue;
                    }
                    for kind in [
                        "bumper_toss",
                        "bumper",
                        "bumper_pop",
                        "bumper_grow",
                        "flip",
                        "pearl",
                        "pearl_bounce",
                        "tilt_start",
                        "tilt_slam",
                    ] {
                        if e.kind == kind {
                            *count.entry(kind).or_default() += 1;
                        }
                    }
                    match e.kind.as_str() {
                        "tilt_start" => {
                            assert!(!in_tilt, "a TILT started inside a TILT");
                            starts += 1;
                            in_tilt = true;
                            open_until = Some(e.f(4));
                            dmg = 0.0;
                        }
                        "tilt_slam" => {
                            slams += 1;
                            in_tilt = false;
                            open_until = None;
                            tilt_dmg.push(dmg);
                        }
                        "hit" => {
                            *hits.entry(e.s(7).to_string()).or_default() += 1;
                            *dealt.entry(e.s(7).to_string()).or_default() += e.f(4) / 6.0;
                            if in_tilt {
                                dmg += e.f(4);
                            }
                        }
                        _ => {}
                    }
                }
                // a TILT always ends (it lets its ball go again), whatever the foe does to it; the one exception is
                // a fight that is over first (the engine stops at the K.O., and the look and the part end an
                // unfinished TILT with the fight), and that one must have ended inside the TILT's own time
                let pair = format!("{} v {} seed {seed}", fighters[0].name, fighters[1].name);
                match open_until {
                    None => assert_eq!(starts, slams, "{pair}: {starts} tilts started, {slams} ended"),
                    Some(until) => {
                        assert_eq!(starts, slams + 1, "{pair}: {starts} tilts started, {slams} ended");
                        let t_end = rec.t_ko.or(rec.events.last().map(|e| e.t)).unwrap_or(0.0);
                        assert!(
                            t_end <= until + 0.1,
                            "{pair}: a TILT due to end at {until:.2} s was still open at {t_end:.2} s"
                        );
                    }
                }
            }
        }
        eprintln!(
            "BASS SAX v {}: the foe won {foe_wins} of 6; a fight's damage: dealt {dealt:.1?}, taken {:.1}",
            foe.name,
            taken / 6.0
        );
    }
    tilt_dmg.sort_by(f64::total_cmp);
    eprintln!(
        "{fights} fights, {kos} K.O.s, BASS SAX won {wins}; {count:?}; hits {hits:?}; tilts' damage {tilt_dmg:.1?}"
    );
    assert_eq!(fights, 48);
    assert!(kos >= fights / 2, "{kos} K.O.s in {fights} fights");
    for kind in [
        "bumper_toss",
        "bumper",
        "bumper_pop",
        "bumper_grow",
        "flip",
        "pearl",
        "pearl_bounce",
        "tilt_start",
    ] {
        assert!(count.get(kind).copied().unwrap_or(0) > 0, "no {kind}: {count:?}");
    }
    for how in ["bumper", "flipper", "pearl", "tilt"] {
        assert!(hits.get(how).copied().unwrap_or(0) > 0, "no {how} hit: {hits:?}");
    }
    // lenient: it neither always wins nor always loses (mirror fights count once each way)
    assert!((5..=43).contains(&wins), "BASS SAX won {wins} of {fights}");
}

#[test]
fn a_seed_replays_the_same() {
    let all = roster();
    let bs = all.iter().find(|f| f.name == "BASS SAX").unwrap();
    let foe = all.iter().find(|f| f.name == "TUBA").unwrap();
    let go = || {
        let setup = Setup {
            fighters: [bs, foe],
            rules: Rules::new(120.0, 3.5),
            seed: 7,
        };
        run(&setup, true).unwrap()
    };
    let (a, b) = (go(), go());
    assert_eq!(a.winner, b.winner);
    assert_eq!(a.events.len(), b.events.len());
    assert_eq!(format!("{:?}", a.events), format!("{:?}", b.events));
}
