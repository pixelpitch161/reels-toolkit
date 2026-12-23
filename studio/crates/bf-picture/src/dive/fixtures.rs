//! Fights by the full health rules, for the tests of what the picture shows of them.

use std::sync::{Arc, OnceLock};

use bf_core::rng::Generator;
use bf_dive::clock::Clock;
use bf_dive::kit::KITS;
use bf_dive::lineup::{Kind, Start};
use bf_dive::record::Match;
use bf_dive::setup::{Pick, Setup};

use super::{DiveArt, DivePicture, RequestArt, stand_in, tests::plain_ball};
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

/// What the picture of `m` is drawn with, asked for by somebody who backs the first fighter.
pub(crate) fn art(m: &Match) -> DiveArt {
    let colour = |f: usize| [60 + 23 * f as u8, 190 - 18 * f as u8, 90 + 19 * f as u8];
    DiveArt {
        names: names(m).iter().map(|n| crate::names::drawn(n).to_string()).collect(),
        colors: (0..m.fighters.len()).map(colour).collect(),
        rings: RINGS.map(|c| c.map(|v| v as u8)).to_vec(),
        request: Some(RequestArt {
            handles: vec!["@stagediver_99".into()],
            comment: "push them all off".into(),
            pick: Some(0),
        }),
        fps: 30,
    }
}

/// The whole picture of `m`, its fighters plain boxes in glass balls.
pub(crate) fn picture(m: &Match, art: DiveArt) -> DivePicture {
    let balls = art.colors.iter().map(|&c| plain_ball(c)).collect();
    let old = Arc::new(stand_in::old_match(m));
    DivePicture::new(old, Arc::new(m.clone()), art, balls).expect("the picture")
}

/// The pictures of the six recorded fights and of six more, one of each other number of fighters at 94, 118 and 173 bpm,
/// built once.
pub(crate) fn pictures() -> &'static [(&'static Match, DivePicture)] {
    static ALL: OnceLock<Vec<(&'static Match, DivePicture)>> = OnceLock::new();
    ALL.get_or_init(|| {
        let more = [1, 3 + 8, 4 + 16, 6, 7 + 8, 3 + 16].map(|i| {
            // (the next one of its kind and tempo that somebody wins in time)
            let mut alike = (i..many().len()).step_by(24).map(|i| &many()[i]);
            let in_time = |m: &&Match| m.t_ko().is_some_and(|t| (48.0..=53.0).contains(&t));
            alike
                .clone()
                .find(in_time)
                .or_else(|| alike.next_back())
                .expect("a fight")
        });
        let all: Vec<&'static Match> = recorded().iter().chain(more).collect();
        all.into_iter().map(|m| (m, picture(m, art(m)))).collect()
    })
}
