//! Picks the fights that the tests and the samples show again: `cargo run --release -p bf-dive --example matches` from
//! `studio` (a few seconds). It writes the recorded fights in `tests/matches`, with which the picture, the music and the
//! story are tested, and the seeds and dials of the sample fight files in `fights/dive`. Do this when the moves, the
//! numbers in `data/tuning.json` or the record change, and look at what the tests then say.
//!
//! Every one of them is the first fight that Find fights would keep, with the dials of its match-up.

use bf_core::fightfile::FightFile;
use bf_dive::clock::Clock;
use bf_dive::dial::dial;
use bf_dive::judge::judge;
use bf_dive::lineup::{Kind, Start};
use bf_dive::play::run;
use bf_dive::record::Match;
use bf_dive::setup::{Pick, Setup};

/// Its name, its kind, its fighters side by side, its stage, and its tempo.
type Fight = (&'static str, Kind, &'static [&'static [&'static str]], Pick, f64);

const FIGHTS: [Fight; 6] = [
    ("duel", Kind::Duel, &[&["FLUTE"], &["TUBA"]], Pick::Plain, 118.0),
    (
        "teams",
        Kind::Teams,
        &[&["EUPHONIUM", "HARP", "SYNTH"], &["SOPRANO SAX", "TIMPANI", "PIANO"]],
        Pick::Ready("twin"),
        118.0,
    ),
    (
        "squads",
        Kind::Teams,
        &[&["FLUTE"; 3], &["EUPHONIUM"; 3]],
        Pick::Ready("field"),
        126.0,
    ),
    (
        "four",
        Kind::Teams,
        &[
            &["CORNET", "OBOE", "BASS SAX", "ORGAN"],
            &["BARITONE HORN", "BASSOON", "BASS DRUM", "TURNTABLES"],
        ],
        Pick::Ready("wide"),
        106.0,
    ),
    (
        "free_for_all",
        Kind::FreeForAll,
        &[&["UKULELE"], &["MARIMBA"], &["OPHICLEIDE"], &["ACCORDION"]],
        Pick::Ready("corners"),
        142.0,
    ),
    (
        "six",
        Kind::FreeForAll,
        &[
            &["TRUMPET"],
            &["HORN"],
            &["CLARINET"],
            &["TENOR SAX"],
            &["CONTRABASS"],
            &["DRUMS"],
        ],
        Pick::Ready("pit"),
        118.0,
    ),
];

/// As the files hold it: every turn, event and light has its own line.
fn written(m: &Match) -> String {
    let mut text = serde_json::to_string(m).expect("a match can be written");
    for list in ["turns", "log", "lights"] {
        text = text.replace(&format!("\"{list}\":[{{"), &format!("\"{list}\":[\n{{"));
    }
    for first in ["sn", "beat"] {
        text = text.replace(&format!("}},{{\"{first}\""), &format!("}},\n{{\"{first}\""));
    }
    text + "\n"
}

/// The set-up with the dials of its match-up, and the first of its fights that Find fights would keep.
fn kept(setup: Setup) -> (Setup, Match) {
    let dials = dial(&setup, &|| false);
    let setup = setup.with_dials(dials.pace, &dials.home);
    let mut fights = (1..5000).map(|seed| run(&setup.with_seed(seed)));
    let fight = fights.find(|m| judge(m).fits()).expect("one of 5000 fits");
    (setup, fight)
}

/// The text of a fight file with `value` after `key = `.
fn with(text: &str, key: &str, value: &str) -> String {
    let lines = text.lines().map(|line| match line.split_once(" = ") {
        Some((k, _)) if k == key => format!("{key} = {value}\n"),
        _ => format!("{line}\n"),
    });
    lines.collect()
}

fn main() {
    let here = env!("CARGO_MANIFEST_DIR");
    for (name, kind, sides, pick, bpm) in FIGHTS {
        let names: Vec<Vec<String>> = sides
            .iter()
            .map(|side| side.iter().map(|n| (*n).to_string()).collect())
            .collect();
        let setup = Setup::new(kind, &names, pick, Start::usual(kind), None, Clock::of_tempo(bpm), 1);
        let setup = setup.expect("a set-up that is allowed");
        let (_, fight) = kept(setup);
        std::fs::write(format!("{here}/tests/matches/{name}.json"), written(&fight)).expect("the file can be written");
        println!(
            "{name}: seed {}, over after {:.1} s",
            fight.seed,
            fight.t_ko().unwrap_or_default()
        );
    }
    for name in ["flutes_vs_euphoniums", "free_for_all", "pairs", "trumpet_vs_tuba_duel"] {
        let path = format!("{here}/../../fights/dive/{name}.toml");
        let text = std::fs::read_to_string(&path).expect("the sample can be read");
        let mut file = FightFile::parse(&text).expect("a fight file");
        // (the old dials would be the first guess for the new ones)
        (file.dive.pace, file.dive.home) = (0.0, Vec::new());
        let (setup, fight) = kept(Setup::from_fight_file(&file, 1).expect("a set-up that is allowed"));
        let home: Vec<String> = setup.home.iter().map(|h| format!("{h:?}")).collect();
        let text = with(&text, "seed", &fight.seed.to_string());
        let text = with(&text, "pace", &format!("{:?}", setup.pace));
        let text = with(&text, "home", &format!("[{}]", home.join(", ")));
        std::fs::write(&path, text).expect("the sample can be written");
        println!(
            "{name}: seed {}, over after {:.1} s",
            fight.seed,
            fight.t_ko().unwrap_or_default()
        );
    }
}
