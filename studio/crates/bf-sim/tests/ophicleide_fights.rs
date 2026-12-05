//! OPHICLEIDE (a Studio fighter, no kit reference): its KEYED SERPENT, SHED SKIN, CONSTRICT and THE SERPENT fight
//! several fighters to the end from both corners without a panic; its moves fire and land, the per-frame `SERPENT`
//! rows are recorded, and a seed replays the same. A lenient balance check: the ophicleide wins some and loses some
//! (the Studio balances a pair by handicap and seed choice).

use bf_sim::roster::{FighterCfg, parse_roster};
use bf_sim::{Rules, Setup, run};

fn roster() -> Vec<FighterCfg> {
    let mut all = parse_roster(include_str!("../../bf-content/data/roster.json")).expect("the roster loads");
    all.extend(parse_roster(include_str!("../../bf-content/data/roster_new.json")).expect("the new roster loads"));
    all
}

#[test]
fn ophicleide_fights_to_the_end() {
    let all = roster();
    let of = |n: &str| {
        all.iter()
            .find(|f| f.name == n)
            .unwrap_or_else(|| panic!("{n} in the roster"))
    };
    let op = of("OPHICLEIDE");
    let (mut fights, mut kos, mut wins) = (0, 0, 0);
    let mut count = std::collections::BTreeMap::<&str, usize>::new();
    let mut hits = std::collections::BTreeMap::<String, usize>::new();
    let mut dealt = std::collections::BTreeMap::<String, f64>::new();
    let (mut caught, mut length) = (0, 0.0);
    for foe in ["TUBA", "EUPHONIUM", "FLUTE", "SNARE DRUM", "OPHICLEIDE"] {
        let foe = of(foe);
        let (mut foe_wins, mut seconds) = (0, 0.0);
        for seed in 1..=4u64 {
            for (side, fighters) in [(0usize, [op, foe]), (1, [foe, op])] {
                let setup = Setup {
                    fighters,
                    rules: Rules::new(120.0, 3.5),
                    seed,
                };
                let rec =
                    run(&setup, true).unwrap_or_else(|e| panic!("{} v {}: {e}", fighters[0].name, fighters[1].name));
                fights += 1;
                kos += usize::from(rec.t_ko.is_some());
                seconds += rec.t_ko.unwrap_or(0.0);
                if rec.winner == Some(side) {
                    wins += 1;
                } else if rec.winner.is_some() {
                    foe_wins += 1;
                }
                assert!(rec.arrays.contains_key("SERPENT"), "the fight records SERPENT");
                for e in &rec.events {
                    if e.who() != Some(side) {
                        continue;
                    }
                    for kind in [
                        "clap",
                        "shed",
                        "husk_clap",
                        "coil",
                        "squeeze",
                        "uncoil",
                        "serpent_rise",
                        "serpent_go",
                        "serpent_gone",
                    ] {
                        if e.kind == kind {
                            *count.entry(kind).or_default() += 1;
                        }
                    }
                    if e.kind == "coil" && e.i(3) == 1 {
                        caught += 1;
                    }
                    if e.kind == "hit" {
                        *hits.entry(e.s(7).to_string()).or_default() += 1;
                        *dealt.entry(e.s(7).to_string()).or_default() += e.f(4);
                    }
                }
                // the body's last recorded length, in ring units
                if let Some(bf_core::recording::Array::Nested(bf_core::event::Value::List(frames))) =
                    rec.arrays.get("SERPENT")
                {
                    use bf_core::event::Value;
                    let last = frames.iter().rev().find_map(|f| {
                        let Value::List(rows) = f else { return None };
                        rows.iter().find_map(|r| match r {
                            Value::List(v)
                                if v.first() == Some(&Value::Int(side as i64)) && v.get(1) == Some(&Value::Int(0)) =>
                            {
                                match v.get(3) {
                                    Some(Value::Float(len)) => Some(*len),
                                    _ => None,
                                }
                            }
                            _ => None,
                        })
                    });
                    length += last.unwrap_or(0.0);
                }
            }
        }
        eprintln!(
            "OPHICLEIDE v {}: the foe won {foe_wins} of 8, {:.0} s a fight",
            foe.name,
            seconds / 8.0
        );
    }
    eprintln!("{fights} fights, {kos} K.O.s, OPHICLEIDE won {wins}; {count:?}; hits {hits:?}");
    eprintln!(
        "damage {:?}; {caught} coils caught; the body ends {:.2} ring units long on average",
        dealt.iter().map(|(k, v)| (k.as_str(), v.round())).collect::<Vec<_>>(),
        length / fights as f64
    );
    assert_eq!(fights, 40);
    assert!(kos >= fights / 2, "{kos} K.O.s in {fights} fights");
    for kind in [
        "clap",
        "shed",
        "husk_clap",
        "coil",
        "squeeze",
        "uncoil",
        "serpent_rise",
        "serpent_go",
    ] {
        assert!(count.get(kind).copied().unwrap_or(0) > 0, "no {kind}: {count:?}");
    }
    for how in ["clap", "coil", "constrict", "butt"] {
        assert!(hits.get(how).copied().unwrap_or(0) > 0, "no {how} hit: {hits:?}");
    }
    // lenient: it neither always wins nor always loses (mirror fights count once each way)
    assert!((4..=36).contains(&wins), "OPHICLEIDE won {wins} of {fights}");
}

#[test]
fn a_seed_replays_the_same() {
    let all = roster();
    let op = all.iter().find(|f| f.name == "OPHICLEIDE").unwrap();
    let foe = all.iter().find(|f| f.name == "TUBA").unwrap();
    let go = || {
        let setup = Setup {
            fighters: [op, foe],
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
