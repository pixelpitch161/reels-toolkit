//! Fights by the full health rules, for the tests of what the picture shows of them.

use std::sync::OnceLock;

use bf_core::rng::Generator;
use bf_dive::clock::Clock;
use bf_dive::kit::KITS;
use bf_dive::lineup::{Kind, Start};
use bf_dive::record::Match;
use bf_dive::setup::{Pick, Setup};

use crate::camera::V3;

/// The six recorded fights of the engine's own tests.
pub(crate) fn recorded() -> &'static [Match] {
    static ALL: OnceLock<Vec<Match>> = OnceLock::new();
    ALL.get_or_init(|| {
        let read = |name: &str| {
            let path = format!("{}/../bf-dive/tests/matches/{name}.json", env!("CARGO_MANIFEST_DIR"));
            let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name}: {e}"))
        };
        ["duel", "teams", "squads", "four", "free_for_all", "six"]
            .map(read)
            .into()
    })
}

/// One fight of `kind` between `sides` at `bpm`, played from `seed` on the plain stage.
pub(crate) fn play(kind: Kind, sides: &[Vec<String>], bpm: f64, seed: u64) -> Match {
    let clock = Clock::of_tempo(bpm);
    let setup = Setup::new(kind, sides, Pick::Plain, Start::usual(kind), None, clock, seed);
    bf_dive::play::run(&setup.expect("a set-up"))
}

/// Every kind and number of fighters: how many stand on each side.
pub(crate) const COUNTS: [(Kind, &[usize]); 8] = [
    (Kind::Duel, &[1, 1]),
    (Kind::Teams, &[2, 2]),
    (Kind::Teams, &[3, 3]),
    (Kind::Teams, &[4, 4]),
    (Kind::FreeForAll, &[1, 1, 1]),
    (Kind::FreeForAll, &[1, 1, 1, 1]),
    (Kind::FreeForAll, &[1, 1, 1, 1, 1]),
    (Kind::FreeForAll, &[1, 1, 1, 1, 1, 1]),
];

/// Three hundred and twenty fights of every kind and number of fighters, anybody against anybody, at 94, 118 and 173 bpm. Not
/// all of them end in time.
pub(crate) fn many() -> &'static [Match] {
    static ALL: OnceLock<Vec<Match>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut rng = Generator::new(23);
        let fight = |i: usize| {
            let (kind, counts) = COUNTS[i % COUNTS.len()];
            let mut any = || KITS[rng.choice_index(KITS.len())].key.to_string();
            let sides: Vec<Vec<String>> = counts.iter().map(|&k| (0..k).map(|_| any()).collect()).collect();
            play(kind, &sides, [94.0, 118.0, 173.0][i / COUNTS.len() % 3], i as u64)
        };
        (0..320).map(fight).collect()
    })
}

/// Each side's ring colour, as the app gives them.
pub(crate) const RINGS: [V3; 6] = [
    [255.0, 214.0, 60.0],
    [176.0, 98.0, 255.0],
    [80.0, 220.0, 120.0],
    [255.0, 90.0, 90.0],
    [90.0, 200.0, 255.0],
    [240.0, 240.0, 240.0],
];

/// Each fighter's ring colour in `m`.
pub(crate) fn rings(m: &Match) -> Vec<V3> {
    m.fighters.iter().map(|f| RINGS[usize::from(f.side) % 6]).collect()
}

/// Each fighter's name in `m`.
pub(crate) fn names(m: &Match) -> Vec<String> {
    m.fighters.iter().map(|f| f.name.clone()).collect()
}

/// When the last knock-out of `m` is seen in the tests that have no fighters to see: two beats after it.
pub(crate) fn seen(m: &Match) -> Option<f64> {
    m.ko().map(|o| m.clock.at(o.beat + 2.0))
}
