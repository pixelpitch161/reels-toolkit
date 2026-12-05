//! BARITONE HORN (a Studio fighter, no kit reference): its TRIAD, INVERSION, SUSPENSION and NOT A EUPHONIUM fight
//! several fighters to the end from both corners without a panic; its moves fire and land, the per-frame `TRIAD`
//! rows are recorded, it never has two triangles at once, and a seed replays the same. A lenient balance check: the
//! baritone wins some and loses some (the Studio balances a pair by handicap and seed choice).

use bf_core::event::Value;
use bf_core::recording::Array;
use bf_sim::roster::{FighterCfg, parse_roster};
use bf_sim::{Rules, Setup, run};

fn roster() -> Vec<FighterCfg> {
    let mut all = parse_roster(include_str!("../../bf-content/data/roster.json")).expect("the roster loads");
    all.extend(parse_roster(include_str!("../../bf-content/data/roster_new.json")).expect("the new roster loads"));
    all
}

const EVENTS: [&str; 9] = [
    "triad",
    "cap_pop",
    "cap_land",
    "cap_cross",
    "chord",
    "suspend",
    "resolve",
    "rope_start",
    "rope_end",
];

#[test]
fn baritone_horn_fights_to_the_end() {
    let all = roster();
    let of = |n: &str| {
        all.iter()
            .find(|f| f.name == n)
            .unwrap_or_else(|| panic!("{n} in the roster"))
    };
    let bh = of("BARITONE HORN");
    let (mut fights, mut kos, mut wins) = (0, 0, 0);
    let mut count = std::collections::BTreeMap::<&str, usize>::new();
    let mut hits = std::collections::BTreeMap::<String, usize>::new();
    let (mut chords, mut chords_landed) = (0, 0);
    for foe in ["EUPHONIUM", "TROMBONE", "SNARE DRUM", "FLUTE", "CELLO", "BARITONE HORN"] {
        let foe = of(foe);
        let mut foe_wins = 0;
        for seed in 1..=4u64 {
            for (side, fighters) in [(0usize, [bh, foe]), (1, [foe, bh])] {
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
                assert!(rec.arrays.contains_key("TRIAD"), "the fight records TRIAD");
                for e in &rec.events {
                    if e.who() != Some(side) {
                        continue;
                    }
                    for kind in EVENTS {
                        if e.kind == kind {
                            *count.entry(kind).or_default() += 1;
                        }
                    }
                    if e.kind == "chord" {
                        chords += 1;
                        chords_landed += usize::from(e.i(3) == 1);
                    }
                    if e.kind == "hit" {
                        *hits.entry(e.s(7).to_string()).or_default() += 1;
                    }
                    // the rope's taps: at least n_min, at most n_max
                    if e.kind == "rope_start" {
                        assert!((6..=12).contains(&e.i(3)), "{} taps", e.i(3));
                    }
                }
            }
        }
        eprintln!("BARITONE HORN v {}: the foe won {foe_wins} of 8", foe.name);
    }
    eprintln!(
        "{fights} fights, {kos} K.O.s, BARITONE HORN won {wins}; {chords_landed} of {chords} chords landed; {count:?}; \
         hits {hits:?}"
    );
    assert_eq!(fights, 48);
    assert!(kos >= fights / 2, "{kos} K.O.s in {fights} fights");
    for kind in EVENTS {
        assert!(count.get(kind).copied().unwrap_or(0) > 0, "no {kind}: {count:?}");
    }
    for how in ["chord", "inversion", "suspend", "suspension", "rope", "not_euph"] {
        assert!(hits.get(how).copied().unwrap_or(0) > 0, "no {how} hit: {hits:?}");
    }
    // a trapper that can be dodged: some chords land, not all
    assert!(
        chords_landed * 10 >= chords && chords_landed < chords,
        "{chords_landed} of {chords}"
    );
    // lenient: it neither always wins nor always loses (mirror fights count once each way)
    assert!((5..=43).contains(&wins), "BARITONE HORN won {wins} of {fights}");
}

/// One cap move at a time: a frame never records two triangles of one fighter, nor more than three caps.
#[test]
fn one_triangle_at_a_time() {
    let all = roster();
    let bh = all.iter().find(|f| f.name == "BARITONE HORN").unwrap();
    let foe = all.iter().find(|f| f.name == "TUBA").unwrap();
    for seed in 1..=6u64 {
        let setup = Setup {
            fighters: [bh, foe],
            rules: Rules::new(140.0, 3.5),
            seed,
        };
        let rec = run(&setup, true).unwrap();
        let Some(Array::Nested(Value::List(frames))) = rec.arrays.get("TRIAD") else {
            panic!("the fight records TRIAD");
        };
        for frame in frames {
            let Value::List(rows) = frame else {
                panic!("a frame of rows")
            };
            let kind_of = |r: &Value| match r {
                Value::List(v) => match (&v[0], &v[1]) {
                    (Value::Int(o), Value::Int(k)) => (*o, *k),
                    _ => panic!("a row starts with its owner and kind"),
                },
                _ => panic!("a row"),
            };
            let n = |k: i64| rows.iter().filter(|r| kind_of(r) == (0, k)).count();
            assert!(n(1) <= 1, "{} triangles", n(1));
            assert!(n(0) <= 3, "{} caps", n(0));
            assert!(n(3) <= 1 && (n(3) == 0 || n(1) == 0), "a rope with a triangle");
        }
    }
}

#[test]
fn a_seed_replays_the_same() {
    let all = roster();
    let bh = all.iter().find(|f| f.name == "BARITONE HORN").unwrap();
    let foe = all.iter().find(|f| f.name == "EUPHONIUM").unwrap();
    let go = || {
        let setup = Setup {
            fighters: [bh, foe],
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
