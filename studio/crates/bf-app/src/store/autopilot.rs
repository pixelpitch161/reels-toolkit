//! The autopilot's book, `config/autopilot.toml` (UR3): the house rules, the usual run, and the run going on (or the
//! last one, for its summary), each pair with its whole draft once the run has started.
//!
//! A book that cannot be read (opened or understood: a passing lock, a newer version's file) starts empty with
//! [`UNREADABLE`]: the rules and the usual run go back to the design's, and a run that was going on is not shown (its
//! held videos stay in the queue, which has its own file). The file is left where it is and marked unread, so the
//! writer moves it aside as `autopilot.unread-N.toml` before the first save writes over it, as it does for the
//! settings, the queue and the history (ruling M2-R9).

use std::io;
use std::path::Path;

use super::{clear_unread, mark_unread, next_aside_name, read_patiently, write_atomic};
use crate::model::Notice;
use crate::model::autopilot::AutopilotBook;

/// What the notice says when the file is there but cannot be read.
pub const UNREADABLE: &str = "The autopilot's file could not be read, so its house rules and usual run start as new \
                              and the last run is not shown.";

/// Reads the book: an empty one and no notice when there is no file; an empty one and [`UNREADABLE`] when it
/// cannot be opened or understood, the file then marked unread and the notice naming the copy the first save keeps.
pub fn load_autopilot(path: &Path) -> (AutopilotBook, Option<Notice>) {
    let unreadable = || {
        mark_unread(path);
        let text = format!(
            "{UNREADABLE} If the autopilot changes first, the old file is kept as {}.",
            next_aside_name(path, "unread")
        );
        (AutopilotBook::default(), Some(Notice { text }))
    };
    let bytes = match read_patiently(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            clear_unread(path);
            return (AutopilotBook::default(), None);
        }
        Err(_) => return unreadable(),
    };
    match std::str::from_utf8(&bytes)
        .ok()
        .and_then(|text| toml::from_str(text).ok())
    {
        Some(book) => {
            clear_unread(path);
            (book, None)
        }
        None => unreadable(),
    }
}

/// Saves the book, all at once (`write_atomic`), making its folder if need be.
pub fn save_autopilot(path: &Path, book: &AutopilotBook) -> io::Result<()> {
    let text = toml::to_string(book).map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    write_atomic(path, text.as_bytes())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use bf_core::fightfile::Game;
    use chrono::NaiveDate;

    use super::*;
    use crate::model::autopilot::{FindLimits, HouseRules, PairShow, Rule, Run, RunPair, Stage, Trust, UsualRun, When};
    use crate::model::draft::{FighterTuning, ShowChoices};
    use crate::model::history::RequestLink;
    use crate::store::TempRoot;

    /// A pair as a run keeps it from Start: its show, and its whole draft with a seed and the captions found.
    fn pair(fighters: [&str; 2], stage: Stage) -> RunPair {
        let mut draft = crate::engine::tests::posted_draft();
        draft.fighters = fighters.map(str::to_string);
        draft.handicap = [0.72, 1.0];
        draft.seed = Some(18_433);
        draft.music_seed = 3_141_592_653;
        draft.venue = bf_core::fightfile::VENUES[5].to_string();
        draft.tuning = vec![FighterTuning {
            fighter: fighters[0].to_string(),
            level: -1.5,
            showy: 1,
            busy: -1,
            hits: 0.5,
            limit: 4,
        }];
        draft.pinned = Some(vec![fighters[1].to_string()]);
        draft.band_level = Some(2.0);
        draft.request.by = "@sample_horns, @sample_slide".to_string();
        draft.request.count = Some(4);
        draft.request.fight = Some("Flute vs Trombone".to_string());
        draft.show = Some(ShowChoices {
            rematch_text: true,
            intro: Default::default(),
            number_size: 110,
            frame_rate: crate::model::FrameRate::Fps30,
        });
        RunPair {
            fighters: fighters.map(str::to_string),
            request: Some(RequestLink {
                fight: "Flute vs Trombone".to_string(),
                handles: vec!["@sample_horns".to_string(), "@sample_slide".to_string()],
                people: 4,
                comment: "Slide wins".to_string(),
            }),
            show: PairShow {
                venue: bf_core::fightfile::VENUES[5].to_string(),
                mood: bf_core::fightfile::VENUE_MOODS[2].to_string(),
                theme: "big_top".to_string(),
                bars: 34,
                rematch: false,
                game: bf_core::fightfile::Game::Boxing,
                bar: Default::default(),
                dive: None,
            },
            uneven: Some((0, 0.63)),
            stage,
            handicap: Some([0.72, 1.0]),
            one_lead_change: true,
            draft: Some(draft),
            order: vec![18_433, 7, 1_099_511_627_776 + 12],
            shown: 3,
            post_day: Some(NaiveDate::from_ymd_opt(2026, 12, 15).unwrap()),
            fixed: vec!["The loudness was evened out.".to_string()],
        }
    }

    fn book() -> AutopilotBook {
        AutopilotBook {
            rules: HouseRules {
                arena: Rule::Fixed(bf_core::fightfile::VENUES[3].to_string()),
                ..HouseRules::default()
            },
            usual: UsualRun {
                trust: Trust::ReadyToPost,
                when: When::Tonight { hour: 23, minute: 30 },
                count: 5,
                ..UsualRun::default()
            },
            find: FindLimits {
                threads: 6,
                seeds: 20_480,
            },
            run: Some(Run {
                id: 7,
                version: "1.27.0".to_string(),
                trust: Trust::ReadyToPost,
                when: When::TONIGHT,
                hold_at: Some(1_765_850_400),
                started: 1_765_800_000,
                pairs: vec![
                    RunPair {
                        draft: None,
                        post_day: None,
                        order: Vec::new(),
                        ..pair(["HORN", "TROMBONE"], Stage::Waiting)
                    },
                    pair(["FLUTE", "TROMBONE"], Stage::Queued { job: 41 }),
                    pair(
                        ["TROMBONE", "FLUTE"],
                        Stage::Done {
                            job: 42,
                            folder: PathBuf::from("Videos").join("trombone_vs_flute"),
                        },
                    ),
                ],
            }),
            next_run: 8,
            self_started: Some(NaiveDate::from_ymd_opt(2026, 12, 14).unwrap()),
        }
    }

    #[test]
    fn the_autopilot_book_round_trips() {
        let root = TempRoot::new("autopilot");
        let path = root.paths().autopilot();
        assert!(path.ends_with(std::path::Path::new("config").join("autopilot.toml")));
        save_autopilot(&path, &book()).unwrap();
        assert_eq!(load_autopilot(&path), (book(), None));
        // the writer saves it the same way
        std::fs::remove_file(&path).unwrap();
        let writer = crate::store::Writer::start(root.paths());
        writer.autopilot(&book());
        writer.flush();
        assert!(writer.problems().is_empty());
        assert_eq!(load_autopilot(&path), (book(), None));
    }

    /// Task 23c: a plan saved before the match chip (the 1.28.0 book, `tests/compat/autopilot-1.28.0.toml`) loads as
    /// before, no pair with a chip, and is written back byte for byte.
    #[test]
    fn an_old_plan_loads_and_writes_back_byte_identical() {
        let frozen = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/compat/autopilot-1.28.0.toml");
        let saved = std::fs::read(&frozen).expect("the 1.28.0 autopilot book");
        let root = TempRoot::new("autopilot-old-plan");
        let path = root.paths().autopilot();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &saved).unwrap();
        let (book, notice) = load_autopilot(&path);
        assert_eq!(notice, None);
        let run = book.run.as_ref().expect("its run");
        assert!(!run.pairs.is_empty());
        assert!(
            run.pairs
                .iter()
                .all(|p| p.show.dive.is_none() && p.show.game == Game::Boxing)
        );
        save_autopilot(&path, &book).unwrap();
        assert!(std::fs::read(&path).unwrap() == saved, "written back byte for byte");
    }

    #[test]
    fn no_file_is_an_empty_book_and_no_notice() {
        let root = TempRoot::new("autopilot-none");
        assert_eq!(
            load_autopilot(&root.paths().autopilot()),
            (AutopilotBook::default(), None)
        );
    }

    #[test]
    fn an_unreadable_book_starts_empty_with_a_notice() {
        let root = TempRoot::new("autopilot-bad");
        let path = root.paths().autopilot();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "run = 5\n").unwrap();
        let (got, notice) = load_autopilot(&path);
        assert_eq!(got, AutopilotBook::default());
        let text = notice.map(|n| n.text).unwrap_or_default();
        assert!(text.starts_with(UNREADABLE), "{text}");
        // not text at all
        std::fs::write(&path, [0xff, 0xfe, 0x00]).unwrap();
        let text = load_autopilot(&path).1.map(|n| n.text).unwrap_or_default();
        assert!(text.starts_with(UNREADABLE), "{text}");
    }

    /// A book that cannot be read (a newer version's, a damaged one) is kept as `autopilot.unread-1.toml` before the
    /// first save writes the new one; a readable book is written over with no copy.
    #[test]
    fn an_unreadable_book_is_kept_before_the_first_save() {
        let root = TempRoot::new("autopilot-kept");
        let paths = root.paths();
        let path = paths.autopilot();
        let kept = paths.config.join("autopilot.unread-1.toml");
        std::fs::create_dir_all(&paths.config).unwrap();
        std::fs::write(&path, "run = 5\n").unwrap();
        let (got, notice) = load_autopilot(&path);
        let text = notice.unwrap().text;
        assert!(
            text.contains("the old file is kept as autopilot.unread-1.toml."),
            "{text}"
        );
        let writer = crate::store::Writer::start(paths.clone());
        writer.autopilot(&got);
        writer.flush();
        assert!(writer.problems().is_empty(), "{:?}", writer.problems());
        assert_eq!(std::fs::read_to_string(&kept).unwrap(), "run = 5\n");
        assert_eq!(load_autopilot(&path), (got, None));
        // read now, so the next save writes over it and keeps nothing
        writer.autopilot(&book());
        writer.flush();
        assert!(writer.problems().is_empty(), "{:?}", writer.problems());
        assert_eq!(load_autopilot(&path), (book(), None));
        assert!(!paths.config.join("autopilot.unread-2.toml").exists());
    }
}
