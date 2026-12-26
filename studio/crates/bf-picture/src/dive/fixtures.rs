//! Fights by the full health rules, for the tests of what the picture shows of them.

use std::sync::{Arc, OnceLock};

use bf_core::rng::Generator;
use bf_dive::clock::Clock;
use bf_dive::kit::{KITS, Slot};
use bf_dive::lineup::{Kind, Start};
use bf_dive::record::{Match, Play};
use bf_dive::setup::{Pick, Setup};
use bf_dive::stage::{Sq, StageMap, that_fit};

use super::cue::Cues;
use super::director::direct;
use super::fighters::Fighters;
use super::fx::{Fx, WHITE, seg, up};
use super::geo::Geo;
use super::moves::{Art, Arts, Played, Scene};
use super::places::Places;
use super::{DiveArt, DivePicture, RequestArt, tests::plain_ball};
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

/// Stages of somebody's own at the limits: as wide, as deep, as narrow and as full of gaps as they may be.
fn own(i: usize) -> Pick {
    let rows: &[&str] = match i % 5 {
        0 => &["##########"; 5],
        1 => &["########"; 12],
        // one square at each end, bridges to them
        2 => &[".######.", "########", "#=####=#", "########", ".######."],
        3 => &["#..####..#", "==######==", "#..####..#", "...####...", "....=....."],
        _ => &[
            "####....", "###=....", "########", "########", "....=###", "....####", "....=...", "....####",
        ],
    };
    Pick::Own(StageMap::parse(rows).expect("a stage"))
}

/// Two hundred and forty fights of every kind and number of fighters on every ready stage they fit on and on stages of
/// somebody's own at the limits, at 94 to 173 bpm.
pub(crate) fn everywhere() -> &'static [Match] {
    static ALL: OnceLock<Vec<Match>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut rng = Generator::new(77);
        let fight = |i: usize| {
            let (kind, counts) = COUNTS[i % COUNTS.len()];
            let mut any = || KITS[rng.choice_index(KITS.len())].key.to_string();
            let sides: Vec<Vec<String>> = counts.iter().map(|&k| (0..k).map(|_| any()).collect()).collect();
            let (ready, j) = (that_fit(counts.iter().sum()), i / COUNTS.len());
            let pick = match j % 3 {
                2 => own(j / 3),
                _ => Pick::Ready(ready[(j - j / 3) % ready.len()].key),
            };
            let clock = Clock::of_tempo([94.0, 118.0, 142.0, 157.0, 173.0][j % 5]);
            let setup = Setup::new(kind, &sides, pick, Start::usual(kind), None, clock, 9000 + i as u64);
            bf_dive::play::run(&setup.expect("a set-up"))
        };
        (0..240).map(fight).collect()
    })
}

/// A fight with everything the picture works out from it before it draws.
pub(crate) struct Staged {
    pub(crate) m: &'static Match,
    pub(crate) geo: Geo,
    pub(crate) cues: Cues,
    pub(crate) places: Places,
    pub(crate) fighters: Fighters,
}

/// `m` as the picture stages it.
pub(crate) fn staged(m: &'static Match) -> Staged {
    let geo = Geo::of(&m.stage);
    let cues = direct(m, &geo, &rings(m));
    let places = Places::new(&cues);
    let fighters = Fighters::new(&cues, &geo, &places);
    Staged {
        m,
        geo,
        cues,
        places,
        fighters,
    }
}

/// The six recorded fights, [`many`] and [`everywhere`], staged.
pub(crate) fn all() -> &'static [Staged] {
    static ALL: OnceLock<Vec<Staged>> = OnceLock::new();
    ALL.get_or_init(|| {
        recorded()
            .iter()
            .chain(many())
            .chain(everywhere())
            .map(staged)
            .collect()
    })
}

/// Every eighth of [`all`], for what takes longer to look at.
pub(crate) fn few() -> impl Iterator<Item = &'static Staged> {
    all().iter().step_by(8)
}

/// Every fighter's four moves, each once: whose, which, a fight that has it and the number of the turn that plays it, one
/// that hits somebody where there is one.
pub(crate) fn moves() -> &'static [(&'static str, Slot, &'static Staged, u32)] {
    static ALL: OnceLock<Vec<(&'static str, Slot, &'static Staged, u32)>> = OnceLock::new();
    ALL.get_or_init(|| {
        let every = KITS.iter().flat_map(|k| Slot::ALL.map(|slot| (k.key, slot)));
        let turns = || all().iter().flat_map(|s| s.cues.acts.iter().map(move |a| (s, a)));
        every
            .map(|(name, slot)| {
                let its = |s: &Staged, sn: u32| {
                    let turn = &s.m.turns[sn as usize - 1];
                    turn.play == Play::Move(slot) && s.m.fighters[turn.who].name == name
                };
                let mut played = turns().filter(|(s, a)| its(s, a.sn));
                let hits = played.clone().find(|(_, a)| !a.does.is_empty());
                let (s, a) = hits
                    .or_else(|| played.next())
                    .unwrap_or_else(|| panic!("{name} {slot:?}"));
                (name, slot, s, a.sn)
            })
            .collect()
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

/// Drawings for everybody, all of them the same: they throw as much light and paint as a move ever does, on the squares
/// round the one that strikes and on everyone it hits. The fighters' own ones aren't known here.
const LOUD: Art = Art {
    play: loud,
    ..Art::NONE
};

fn loud(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (me, col) = (s.foot(p.who), s.ring(p.who));
    let left = 1.0 - seg(b, 0.0, 1.5);
    if b >= 0.0 && left > 0.0 {
        let (c, r) = fx.geo().square_at(me);
        for (c, r) in (r - 1..=r + 1).flat_map(|r| (c - 1..=c + 1).map(move |c| (c, r))) {
            fx.square(Sq::new(c as i8, r as i8), col, left);
        }
        fx.pool(me, 130.0, WHITE, left);
        fx.shock(me, 170.0, b / 1.5, WHITE);
    }
    for hit in &p.blows {
        let (age, foot) = ((b - hit.b) * s.beat, s.foot(hit.who));
        let (at, way) = s.side(hit.who, me);
        if (0.0..0.2).contains(&age) {
            fx.beam(up((me.0, me.1 - 50.0), at.2), at, 14.0, col, 1.0 - age / 0.2);
        }
        fx.blow(at, Some(way), col, 1.2, age, p.sn.into());
        fx.shock(foot, 140.0, seg(age, 0.0, 0.4), s.color(p.who));
        fx.scorch(foot, 90.0, 1.0 - seg(age, 0.0, 1.0), p.sn.into());
    }
}

/// What the picture of `m` is drawn with, asked for by somebody who backs the first fighter.
pub(crate) fn art(m: &Match) -> DiveArt {
    let colour = |f: usize| [60 + 23 * f as u8, 190 - 18 * f as u8, 90 + 19 * f as u8];
    DiveArt {
        names: names(m).iter().map(|n| crate::names::drawn(n).to_string()).collect(),
        colors: (0..m.fighters.len()).map(colour).collect(),
        rings: RINGS.map(|c| c.map(|v| v as u8)).to_vec(),
        records: (0..m.fighters.len() as u32)
            .map(|f| [[3, 1], [12, 10], [0, 0]][f as usize % 3])
            .collect(),
        request: Some(RequestArt {
            handles: vec!["@stagediver_99".into()],
            comment: "push them all off".into(),
            pick: Some(0),
        }),
        fps: 30,
        moves: Arts(|_| Some(&LOUD)),
    }
}

/// The whole picture of `m`, its fighters plain boxes in glass balls.
pub(crate) fn picture(m: &Match, art: DiveArt) -> DivePicture {
    let balls = art.colors.iter().map(|&c| plain_ball(c)).collect();
    DivePicture::new(Arc::new(m.clone()), art, balls).expect("the picture")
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
