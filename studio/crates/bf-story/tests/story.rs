//! `bf_story::story` and `score` on the committed recordings of the example episode (the five reference fights,
//! `no_ko.bfrec` and the 15 scenario recordings):
//!
//! - `Story.lead` against the recording's `HP` array.
//! - A fight with no K.O. is "not a fit" with the reason "no K.O.", and nothing panics.

use std::fs;
use std::path::{Path, PathBuf};

use bf_core::fightfile::FightFile;
use bf_core::grid::Grid;
use bf_core::recording::{Array, Recording};
use bf_core::roster::{FighterCfg, parse_roster};
use bf_core::show::{Show, ShowError};
use bf_story::{BeatSheet, Story, score, story};

fn studio() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fights() -> PathBuf {
    studio().join("reference/fights/flute_vs_trombone")
}

fn recording(name: &str) -> Recording {
    Recording::read(&fights().join(name)).unwrap()
}

fn fight_file() -> FightFile {
    let text = fs::read_to_string(studio().join("fights/flute_vs_trombone.toml")).unwrap();
    FightFile::parse(&text).unwrap()
}

fn grid() -> Grid {
    fight_file().grid()
}

fn roster() -> Vec<FighterCfg> {
    let text = fs::read_to_string(studio().join("crates/bf-content/data/roster.json")).unwrap();
    parse_roster(&text).unwrap()
}

fn fighter<'a>(roster: &'a [FighterCfg], name: &str) -> &'a FighterCfg {
    roster
        .iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("{name} is not in the roster"))
}

/// The example episode's beat sheet (FLUTE left, TROMBONE right, as the kit builds `CAP_TARGETS`).
fn sheet() -> BeatSheet {
    let r = roster();
    BeatSheet::series([fighter(&r, "FLUTE"), fighter(&r, "TROMBONE")])
}

/// The low abilities' names in the recording's fighter order (`story.lows()` under that recording's episode).
fn low_names(rec: &Recording) -> [String; 2] {
    let r = roster();
    [
        fighter(&r, &rec.names[0]).low.name.clone(),
        fighter(&r, &rec.names[1]).low.name.clone(),
    ]
}

fn story_of(rec: &Recording) -> Story {
    let lows = low_names(rec);
    story(rec, &grid(), &sheet(), [&lows[0], &lows[1]])
}

/// The committed recordings, by their path under the episode's folder.
fn all_names() -> Vec<String> {
    let mut names = Vec::new();
    for sub in ["", "scenarios/"] {
        for e in fs::read_dir(fights().join(sub)).unwrap() {
            let name = e.unwrap().file_name().into_string().unwrap();
            if name.ends_with(".bfrec") {
                names.push(format!("{sub}{name}"));
            }
        }
    }
    names.sort();
    names
}

/// `HP[i]` of a recording as `(hp0, hp1)`.
fn hp_row(rec: &Recording, i: usize) -> (f64, f64) {
    match &rec.arrays["HP"] {
        Array::F64 { shape, data } => {
            assert_eq!(shape[1], 2);
            (data[2 * i], data[2 * i + 1])
        }
        other => panic!("HP is {other:?}"),
    }
}

#[test]
fn the_lead_follows_the_recorded_hp() {
    // A hit at time t shows in the first recorded frame at or after t (frame i is the state at t_fight + i / 30;
    // the last frame of a K.O. fight is the K.O.). Where the next hit shows in the same frame, the frame holds
    // both: that hit is skipped (only the last hit of each frame is compared), and the skips are counted.
    let g = grid();
    let mut checked = 0;
    let mut skipped = 0;
    let mut hits = 0;
    for name in all_names() {
        let rec = recording(&name);
        let st = story_of(&rec);
        let hit_t: Vec<f64> = rec.events.iter().filter(|e| e.kind == "hit").map(|e| e.t).collect();
        assert_eq!(st.lead.len(), hit_t.len(), "{name}: one lead point per hit");
        let last = rec.frames() - 1;
        let frame_t = |i: usize| g.t_fight + i as f64 * 4.0 / 120.0;
        let frame_of = |t: f64| {
            let mut i = 0;
            while i < last && frame_t(i) < t - 1e-4 {
                i += 1;
            }
            i
        };
        let frames: Vec<usize> = hit_t.iter().map(|&t| frame_of(t)).collect();
        for (k, &(t, lead)) in st.lead.iter().enumerate() {
            assert_eq!(t.to_bits(), hit_t[k].to_bits(), "{name}: lead[{k}] time");
            hits += 1;
            let i = frames[k];
            if frames.get(k + 1) == Some(&i) {
                assert!(hit_t[k + 1] >= t, "{name}: hits out of time order at {k}");
                skipped += 1;
                continue;
            }
            let (a, b) = hp_row(&rec, i);
            assert_eq!(
                lead.to_bits(),
                (a - b).to_bits(),
                "{name}: lead[{k}] at {t} against HP frame {i}: {lead} vs {}",
                a - b
            );
            checked += 1;
        }
    }
    // Pinned for the 21 committed recordings: every hit is either compared or shares its frame with the next one.
    assert!(hits > 0);
    assert_eq!((hits, checked, skipped), (1775, 1656, 119));
}

#[test]
fn no_ko_is_not_a_fit() {
    let sheet = sheet();
    let ff = fight_file();
    let real = recording("no_ko.bfrec");
    assert_eq!((real.winner, real.t_ko), (None, None));
    let mut cleared = recording("ep392.bfrec");
    cleared.winner = None;
    cleared.t_ko = None;
    for (what, rec) in [("no_ko.bfrec", &real), ("ep392 cleared", &cleared)] {
        let st = story_of(rec);
        assert_eq!((st.winner, st.t_ko), (None, None), "{what}");
        assert_eq!(st.winner_hp, 100.0, "{what}");
        let v = score(&st, &sheet);
        assert!(!v.fits, "{what}");
        assert_eq!(v.misses, ["no K.O."], "{what}");
        let mut ff = ff.clone();
        ff.seed = Some(rec.seed);
        assert_eq!(Show::new(rec, &ff).unwrap_err(), ShowError::NoKo, "{what}");
    }
}
