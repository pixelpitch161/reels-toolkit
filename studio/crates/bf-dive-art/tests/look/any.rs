//! Fights by the dice, gone through without filming them ([`DivePicture::rehearse`]): is there a moment that can't be drawn?
//! The scenes show a move a few times, and in a fight it meets more than anybody thinks of: a body that is gone, nobody left
//! to hit, a square that has fallen in.
//!
//! `DIVE_LOOK_ANY=1000..2000 cargo test --release -p bf-dive-art --test look -- any_fight` goes through those thousand fights
//! (a quarter of a second each); without it there are only a few.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_core::rng::Generator;
use bf_dive::kit::KITS;
use bf_dive::play::run;
use bf_dive::record::Match;
use bf_dive::setup::Setup;
use bf_dive::stage::{PLAIN, READY};

use super::on_all_cores;

/// The kinds of fight: how many sides, and how many fighters on each.
const KINDS: [(&str, usize, usize); 6] = [
    ("duel", 2, 1),
    ("teams", 2, 2),
    ("teams", 2, 3),
    ("teams", 2, 4),
    ("free_for_all", 4, 1),
    ("free_for_all", 6, 1),
];

/// Fight number `n`: its kind, its fighters, its stage and its tempo by the dice. None when the stage has no room for them.
fn by_the_dice(n: u64) -> Option<(FightFile, Match)> {
    let mut rng = Generator::new(n);
    let mut one_of = |n: usize| ((rng.random() * n as f64) as usize).min(n - 1);
    let (kind, sides, each) = KINDS[one_of(KINDS.len())];
    let stages: Vec<&str> = [PLAIN].into_iter().chain(READY.iter().map(|r| r.key)).collect();
    let mut left: Vec<&str> = KITS.iter().map(|k| k.key).collect();
    let mut side = || (0..each).map(|_| left.remove(one_of(left.len())).to_string()).collect();
    let mut ff = FightFile::parse(include_str!("../../../../fights/dive/pairs.toml")).expect("a fight file");
    ff.dive.sides = (0..sides).map(|_| side()).collect::<Vec<Vec<String>>>();
    ff.fighters = ff.dive.sides.iter().take(2).map(|s| s[0].clone()).collect();
    ff.dive.kind = kind.to_string();
    ff.dive.stage = stages[one_of(stages.len())].to_string();
    ff.dive.start = if kind == "free_for_all" { "corners" } else { "line" }.to_string();
    (ff.dive.map, ff.dive.squares) = (Vec::new(), Vec::new());
    (ff.dive.pace, ff.dive.home) = (0.0, Vec::new());
    ff.tempo_bpm = 94.0 + one_of(80) as f64;
    ff.music.roles = Default::default();
    let m = run(&Setup::from_fight_file(&ff, n).ok()?);
    Some((ff, m))
}

/// The numbers `DIVE_LOOK_ANY` asks for.
fn asked() -> std::ops::Range<u64> {
    let all = std::env::var("DIVE_LOOK_ANY").unwrap_or("0..12".to_string());
    let (from, to) = all.split_once("..").expect("from..to");
    from.parse().expect("a number")..to.parse().expect("a number")
}

#[test]
fn any_fight_can_be_drawn() {
    let all: Vec<u64> = asked().collect();
    let faults = on_all_cores(all.len(), |i| {
        let Some((ff, m)) = by_the_dice(all[i]) else {
            return Vec::new();
        };
        let (m, who) = (Arc::new(m), format!("{:?} on {}", ff.dive.sides, ff.dive.stage));
        let pic = bf_dive_art::build_dive_picture(m.clone(), &ff, 30).expect("the picture");
        // (a little more than a beat, so that all parts of the beat have their turn)
        let beats = (0..).map(|k| 0.4 + 1.03 * f64::from(k));
        let frames = beats.map(|b| (m.clock.at(b) * 30.0).round() as usize);
        frames
            .take_while(|&f| f < pic.nf())
            .filter(|&f| catch_unwind(AssertUnwindSafe(|| pic.rehearse(f))).is_err())
            .map(|f| format!("fight {}, frame {f}: {who}", all[i]))
            .collect()
    });
    let faults = faults.concat();
    assert!(faults.is_empty(), "can't be drawn:\n{}", faults.join("\n"));
}
