//! ENGLISH HORN (a Studio fighter, no kit reference): its THE SWAN, RIVER OF TUONELA, STILL WATER and NEITHER ENGLISH
//! NOR A HORN fight several fighters to the end from both corners without a panic; its moves fire and land, the
//! per-frame `TUONELA` rows are recorded, the swan is never in two places, and a seed replays the same. A lenient
//! balance check: the English horn wins some and loses some (the Studio balances a pair by handicap and seed choice).

use bf_core::event::Value;
use bf_core::recording::Array;
use bf_sim::roster::{FighterCfg, parse_roster};
use bf_sim::{Rules, Setup, run};

fn roster() -> Vec<FighterCfg> {
    let mut all = parse_roster(include_str!("../../bf-content/data/roster.json")).expect("the roster loads");
    all.extend(parse_roster(include_str!("../../bf-content/data/roster_new.json")).expect("the new roster loads"));
    all
}

const EVENTS: [&str; 10] = [
    "glide",
    "swan_strike",
    "river",
    "river_tick",
    "river_end",
    "still",
    "still_burst",
    "neither",
    "stamp",
    "alto_oboe",
];

#[test]
fn english_horn_fights_to_the_end() {
    let all = roster();
    let of = |n: &str| {
        all.iter()
            .find(|f| f.name == n)
            .unwrap_or_else(|| panic!("{n} in the roster"))
    };
    let eh = of("ENGLISH HORN");
    let (mut fights, mut kos, mut wins) = (0, 0, 0);
    let mut count = std::collections::BTreeMap::<&str, usize>::new();
    let mut hits = std::collections::BTreeMap::<String, usize>::new();
    let (mut strikes, mut strikes_landed, mut bursts, mut bursts_landed) = (0, 0, 0, 0);
    for foe in ["OBOE", "TROMBONE", "SNARE DRUM", "FLUTE", "CELLO", "ENGLISH HORN"] {
        let foe = of(foe);
        let mut foe_wins = 0;
        for seed in 1..=4u64 {
            for (side, fighters) in [(0usize, [eh, foe]), (1, [foe, eh])] {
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
                assert!(rec.arrays.contains_key("TUONELA"), "the fight records TUONELA");
                for e in &rec.events {
                    if e.who() != Some(side) {
                        continue;
                    }
                    for kind in EVENTS {
                        if e.kind == kind {
                            *count.entry(kind).or_default() += 1;
                        }
                    }
                    if e.kind == "swan_strike" {
                        strikes += 1;
                        strikes_landed += usize::from(e.i(3) == 1);
                    }
                    if e.kind == "still_burst" {
                        bursts += 1;
                        bursts_landed += usize::from(e.i(3) == 1);
                    }
                    if e.kind == "hit" {
                        *hits.entry(e.s(7).to_string()).or_default() += 1;
                    }
                }
            }
        }
        eprintln!("ENGLISH HORN v {}: the foe won {foe_wins} of 8", foe.name);
    }
    eprintln!(
        "{fights} fights, {kos} K.O.s, ENGLISH HORN won {wins}; {strikes_landed} of {strikes} strikes landed, \
         {bursts_landed} of {bursts} bursts; {count:?}; hits {hits:?}"
    );
    assert_eq!(fights, 48);
    assert!(kos >= fights / 2, "{kos} K.O.s in {fights} fights");
    for kind in EVENTS {
        assert!(count.get(kind).copied().unwrap_or(0) > 0, "no {kind}: {count:?}");
    }
    for how in ["swan", "cold", "reflection", "stamp", "alto_oboe"] {
        assert!(hits.get(how).copied().unwrap_or(0) > 0, "no {how} hit: {hits:?}");
    }
    // a swan that can be dodged: some strikes land, not all
    assert!(
        strikes_landed * 10 >= strikes && strikes_landed < strikes,
        "{strikes_landed} of {strikes}"
    );
    // lenient: it neither always wins nor always loses (mirror fights count once each way)
    assert!((5..=43).contains(&wins), "ENGLISH HORN won {wins} of {fights}");
}

/// One swan: a frame never records two swans or two waters of one fighter.
#[test]
fn one_swan_at_a_time() {
    let all = roster();
    let eh = all.iter().find(|f| f.name == "ENGLISH HORN").unwrap();
    let foe = all.iter().find(|f| f.name == "TUBA").unwrap();
    for seed in 1..=6u64 {
        let setup = Setup {
            fighters: [eh, foe],
            rules: Rules::new(140.0, 3.5),
            seed,
        };
        let rec = run(&setup, true).unwrap();
        let Some(Array::Nested(Value::List(frames))) = rec.arrays.get("TUONELA") else {
            panic!("the fight records TUONELA");
        };
        for frame in frames {
            let Value::List(rows) = frame else {
                panic!("a frame of rows")
            };
            let kind_of = |r: &Value| match r {
                Value::List(v) => {
                    assert_eq!(v.len(), 10, "a row of 10");
                    match (&v[0], &v[1]) {
                        (Value::Int(o), Value::Int(k)) => (*o, *k),
                        _ => panic!("a row starts with its owner and kind"),
                    }
                }
                _ => panic!("a row"),
            };
            for k in 0..5 {
                let n = rows.iter().filter(|r| kind_of(r) == (0, k)).count();
                assert!(n <= 1, "{n} rows of kind {k}");
            }
        }
    }
}

#[test]
fn a_seed_replays_the_same() {
    let all = roster();
    let eh = all.iter().find(|f| f.name == "ENGLISH HORN").unwrap();
    let foe = all.iter().find(|f| f.name == "OBOE").unwrap();
    let go = || {
        let setup = Setup {
            fighters: [eh, foe],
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
